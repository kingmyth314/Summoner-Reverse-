// tools/rust-camera-difftest.mjs - the camera module's differential test (Rust port round 1, 2026-12-13;
// src/rust/notes/camera.md). Builds the Rust crate, compiles game/unnamed_camera_0x4778b0.cpp and
// modern/rust_camera.cpp with RUST_CAMERA and the 64-bit build's float flags, links them with the stand-ins of
// src/rust/pathfinding/src/camera/difftest.cpp, and runs the 41 ported functions on random camera states, the C++
// and the Rust on the same input, comparing the results word by word.
//
//   node tools/rust-camera-difftest.mjs [--cases N] [--seed S] [--features F] [--no-run] [--check-wrapper]
//
// --check-wrapper: the glue is built with RUST_CAMERA_CHECK instead, and the harness calls the public camera:: names in
// random sequences on game_camera, so the check mode itself (snapshots, the two orders, the deferred delete, the
// free-look masking, the counters) runs outside the game; its difference lines and its report are printed.
//
// Needs CLANG_DIR (llvm-mingw) and cargo. The crate's other modules refer to C++ globals this harness does not define;
// they are never called here, so the link lets unresolved symbols through (lld -force:unresolved), and this
// tool fails if any of the camera's own symbols is among them.
import { mkdirSync, existsSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { cargoBuildRust } from "./rust-build.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
const CLANG = process.env.CLANG_DIR;
if (!CLANG || !existsSync(join(CLANG, "clang++.exe"))) { console.error("CLANG_DIR is not set (llvm-mingw's bin)"); process.exit(2); }

const lib = cargoBuildRust(repo, { features: opt("--features", "") });
const out = join(repo, "build", "camera-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_CAMERA"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk")];
const checkWrapper = args.includes("--check-wrapper");
if (checkWrapper) flags.push("-DRUST_CAMERA_CHECK", "-DCHECK_WRAPPER");
const units = [join(src, "game", "unnamed_camera_0x4778b0.cpp"), join(src, "modern", "rust_camera.cpp"),
  join(repo, "src", "rust", "pathfinding", "src", "camera", "difftest.cpp")];
const objs = [];
for (const u of units) {
  const obj = join(out, u.replace(/^.*[\\/]/, "").replace(/\.cpp$/, ".o"));
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  objs.push(obj);
}
const exe = join(out, checkWrapper ? "camera-checktest.exe" : "camera-difftest.exe");
const l = spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, lib,
  "-Wl,-Xlink=-force:unresolved"], { encoding: "latin1", maxBuffer: 1 << 28 });   // the unresolved names of the grown library pass 1 MB: with the default buffer the linker was killed, status null (2026-12-23)
const missing = ((l.stdout || "") + (l.stderr || "")).split(/\r?\n/).filter((s) => /undefined symbol: (rs_)?camera/.test(s));  // the camera module's own names (2026-12-14: other modules' shims such as rs_cb_pl_camera_set_target are not)
if (l.status !== 0 || missing.length) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
console.log(`built ${exe}`);
if (args.includes("--no-run")) process.exit(0);
const t0 = Date.now();
const r = spawnSync(exe, [opt("--cases", checkWrapper ? "20000" : "100000"), opt("--seed", "1")], { stdio: "inherit" });
console.log(`(${((Date.now() - t0) / 1000).toFixed(1)} s)`);
process.exit(r.status ?? 1);
