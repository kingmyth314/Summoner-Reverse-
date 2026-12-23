// The differential test of the Vulkan back end's drawing half in Rust (round 14 stage 2, 2026-12-22, lane vk_b;
// src/rust/notes/vk_host.md): the real C++ units modern/vk_draw.cpp, vk_tcache.cpp and vk_scene_level.cpp (compiled into
// src/rust/pathfinding/src/host_vk_draw/difftest.cpp with stand-ins for the device, the game and recorders behind the Vulkan
// function pointers) against the Rust pure parts (host_vk_draw/pure.rs, compiled alone with rustc through difftest_root.rs) on
// random inputs: the pipelines' blend factors, gr_opengl_set_mode's state, the viewport mapping, vk_draw's scissor and push
// constants, the tmapper's and bitmap's vertices, the read-back box filter, the texture sizes and levels, the image memory's
// free lists, the draw list's renumbering of indices. No game files, no Vulkan device.
//
//   node tools/rust-host_vk_draw-difftest.mjs [--seeds N (6)] [--n N (2000)] [--no-mutants] [--no-run]
//
// Each seed must give "all the same"; each mutant (pure.rs's m(1..12), --cfg vkb_mutants) and the planted fault 1
// ([Debug] RustVkDrawFault=1, the blend factor) must be caught (a check differs). Links an exe: run it through the build lock.
// Output: build/host_vk_draw-difftest.
import { mkdirSync, existsSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { findCargo, RUST_TARGET } from "./rust-build.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
const CLANG = process.env.CLANG_DIR, SDK = process.env.VULKAN_SDK;
if (!CLANG || !existsSync(join(CLANG, "clang++.exe"))) { console.error("CLANG_DIR is not set (llvm-mingw's bin)"); process.exit(2); }
if (!SDK || !existsSync(join(SDK, "Include", "vulkan", "vulkan.h"))) { console.error("VULKAN_SDK is not set (the LunarG SDK)"); process.exit(2); }
const out = join(repo, "build", "host_vk_draw-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const rustDir = join(repo, "src", "rust", "pathfinding", "src", "host_vk_draw");

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
const tool = (exe, argv, what) => {
  const r = spawnSync(exe, argv, { encoding: "latin1", maxBuffer: 1 << 28 });
  if (r.status !== 0 && what) { console.error(`${what} failed\n${r.stdout}${r.stderr}`); process.exit(1); }
  return r;
};
const lib = join(out, "libvkb.a");
tool(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "vkb", "--target", RUST_TARGET, "-C", "opt-level=2",
  "-C", "panic=abort", "-C", "codegen-units=1", "--cfg", "vkb_mutants", "-A", "warnings", "-o", lib, join(rustDir, "difftest_root.rs")], "rustc");

// vk_draw.cpp includes the link build's generated shader words; the pipelines are only recorded here, so two stand-in words do.
writeFileSync(join(out, "vk_shaders.h"), "static const unsigned int vk_spv_gr_vert[1] = { 0x07230203 };\nstatic const unsigned int vk_spv_gr_frag[1] = { 0x07230203 };\n");
// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, without RUST_HOST_VK_DRAW (the C++ names).
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-Wno-c++11-narrowing", "-D_MT",
  "-D_WIN32", "-DWIN32", ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "MODERN_VULKAN"].map((d) => `-D${d}`),
  "-I", out, "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", src, "-I", join(SDK, "Include")];
const obj = join(out, "difftest.o");
tool(join(CLANG, "clang++.exe"), [...flags, "-c", join(rustDir, "difftest.cpp"), "-o", obj], "compile difftest.cpp");
const exe = join(out, "vk_draw-difftest.exe");
tool(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, obj, lib, "-lkernel32", "-luser32"], "link");
console.log(`built ${exe}`);
if (args.includes("--no-run")) process.exit(0);

let bad = 0;
const run = (seed, n, mutant, fault) => spawnSync(exe, [String(seed), String(n), String(mutant), String(fault)], { encoding: "latin1", cwd: out });
const n = Number(opt("--n", "2000"));
const seeds = Number(opt("--seeds", "6"));
for (let s = 1; s <= seeds; s++) {
  const r = run(s, n, 0, 0);
  const ok = r.status === 0;
  if (!ok) bad++;
  console.log(`seed ${s}: ${ok ? "all the same" : "DIFFERENT"}\n${(r.stdout || "").trim().split("\n").map((l) => "  " + l).join("\n")}`);
}
if (!args.includes("--no-mutants")) {
  for (let m = 1; m <= 12; m++) {
    let caught = "";
    for (let s = 1; s <= 3 && !caught; s++) {
      const r = run(100 + s, n, m, 0);
      if (r.status !== 0) caught = (r.stdout || "").split("\n").filter((l) => /DIFFERENT/.test(l)).map((l) => l.split(":")[0]).join(", ");
    }
    if (!caught) bad++;
    console.log(`mutant ${m}: ${caught ? `caught (${caught})` : "NOT CAUGHT"}`);
  }
  const r = run(1, 10, 0, 1);
  const caught = r.status !== 0 && /pipelines: .*DIFFERENT/.test(r.stdout || "");
  if (!caught) bad++;
  console.log(`fault 1 (blend pair 3's destination factor): ${caught ? "caught (pipelines)" : "NOT CAUGHT"}`);
}
console.log(bad ? `${bad} checks failed` : "all checks passed");
process.exit(bad ? 1 : 0);
