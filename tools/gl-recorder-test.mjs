// Build and run the test of the OpenGL recorder (src/decomp/modern/gl_shims.cpp, gl_shim_rec_* / gl_shim_replay_*; round 11,
// 2026-12-19; src/rust/notes/gl_trace.md, "The recorder"). No game files, no window: without a context OpenGL does nothing.
// usage: node tools/gl-recorder-test.mjs      needs CLANG_DIR (llvm-mingw). Exit code 0: every case as expected.
import { mkdirSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), ".."), out = join(repo, "build", "gl-recorder-test");
const clang = process.env.CLANG_DIR && join(process.env.CLANG_DIR, "clang++.exe");
if (!clang) { console.error("CLANG_DIR is not set (llvm-mingw's bin)"); process.exit(2); }
mkdirSync(out, { recursive: true });
const run = (exe, args) => { const r = spawnSync(exe, args, { stdio: "inherit" }); if (r.status !== 0) process.exit(r.status ?? 1); };
const exe = join(out, "gl-recorder-test.exe"), inc = join(repo, "src", "decomp");
run(clang, ["--target=x86_64-w64-mingw32", "-fms-extensions", "-fno-strict-aliasing", "-O1", "-static", "-w", "-DWIN32", "-D_MT", "-DMODERN_BUILD",
  "-DFIXED_BUILD", "-DREBUILT_OPENGL", `-I${join(inc, "include")}`, `-I${inc}`, join(inc, "modern", "gl_shims.cpp"),
  join(repo, "tools", "gl-recorder-test.cpp"), "-lopengl32", "-o", exe]);
run(exe, []);
