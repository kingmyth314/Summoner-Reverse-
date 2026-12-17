// Standalone link of the decompiled source: every unit of src/decomp compiled with its VC6 flags (vc6-flags.txt),
// plus the link support in src/link (DirectX 7 GUIDs, import-library stubs for binkw32.dll and EAX.DLL, the
// temporary libjpeg stub), linked against VC6's libraries into build/link/Sum-rebuilt.exe.
//
//   node tools/link-build.mjs [--config shipped|fixed|experimental] [--recompile] [--force] [--define NAME ...] [--out DIR]
//                             [--compiler clang [--arch x64 [--rust | --rust-check | --retire MODULE] [--profile-units U1,U2]]]
//
// Objects are cached in DIR/obj and rebuilt when the source or a header it includes is newer (or with --recompile;
// shader files need it). A build with other --define options than the last one (DIR/defines.txt) recompiles everything: a
// unit compiled without SHIPPED_NOCD asks for the CD. --force links even with unresolved symbols (/FORCE:UNRESOLVED), for inventories. --define adds
// a /D to every game unit (for example SHIPPED_NOCD, the no-CD edit the shipped Sum.exe carries, D2600). Prints the
// unresolved and multiply defined symbols. Needs VC6_DIR (the VC98 folder of Visual C++ 6.0 SP5).
import { readFileSync, writeFileSync, mkdirSync, existsSync, statSync, readdirSync, rmSync } from "node:fs";
import { execFileSync, spawnSync } from "node:child_process";
import { join, resolve, dirname, basename } from "node:path";
import { fileURLToPath } from "node:url";
import { cargoBuildRust } from "./rust-build.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const flag = (n) => args.includes(n);
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
// --config: the build configurations of docs/builds.md, each a define set, its own output folder (so switching does
// not recompile the others) and its own exe name. Without --config the build is as before (--define only,
// build/link, Sum-rebuilt.exe). FIXED_BUILD / EXPERIMENTAL_BUILD never reach vc6-compare, vc6-sweep or hybrid-build: the byte
// matching only ever sees the shipped code.
const CONFIGS = {
  shipped: { defines: [], dir: "link", name: "Sum-rebuilt" },
  fixed: { defines: ["FIXED_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL"], dir: "link-fixed", name: "Sum-fixed" },
  experimental: { defines: ["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL"], dir: "link-exp", name: "Sum-exp" },
};
const configName = opt("--config");
if (configName && !CONFIGS[configName]) { console.error(`unknown --config ${configName} (shipped, fixed, experimental)`); process.exit(2); }
const config = CONFIGS[configName ?? "shipped"];
const defines = [...(configName ? config.defines : []), ...args.flatMap((a, i) => (a === "--define" ? [args[i + 1]] : []))]
  .filter((d, i, a) => a.indexOf(d) === i);
// --compiler clang (docs/future/modern-port.md, rung L1): the same units, defines and libraries, compiled by clang in
// its MSVC mode (target i686-pc-windows-msvc, _MSC_VER 1200, VC6's headers) and linked by lld in its MSVC mode
// against VC6's libraries, so the exe keeps the MSVC name mangling the address table needs. CLANG_DIR is the folder
// with clang++.exe and ld.lld.exe. Output: build/<config dir>-clang, <exe name>-clang.exe.
const useClang = opt("--compiler", "vc6") === "clang";
// MODERN_BUILD (rung L2): the plain C++ form where the matching source keeps a VC6-only device or the original's
// undefined behaviour (docs/future/modern-port.md). Only the clang build defines it.
if (useClang && !defines.includes("MODERN_BUILD")) defines.push("MODERN_BUILD");
const CLANG = process.env.CLANG_DIR;
if (useClang && (!CLANG || !existsSync(join(CLANG, "clang++.exe")))) {
  console.error("--compiler clang needs CLANG_DIR: the folder with clang++.exe and ld.lld.exe (LLVM 16 or later).");
  process.exit(2);
}
// --arch x64 (rung L3, clang only): the x86_64 build, with llvm-mingw's 64-bit headers, C runtime and import
// libraries instead of VC6's (VC6 has none for 64-bit). OpenGL only: Direct3D 7, Glide, EAX and Bink have no 64-bit
// DLLs (src/link/x64_stubs.c answers their calls with failure). No address table: SummonerFix is 32-bit, so a 64-bit
// exe runs without it.
const x64 = opt("--arch", "x86") === "x64";
if (x64 && !useClang) { console.error("--arch x64 needs --compiler clang"); process.exit(2); }
// --rust / --rust-check (docs/future/rust-port.md, 2026-12-12; 64-bit clang only): the pathfinding geometry unit
// (game/unnamed_pfgeom_0x4a4ee0.cpp, the pilot) and the runtime part of the pathfinding unit (game/pathfinding.cpp,
// the second module) also come from Rust (src/rust/pathfinding, built here with cargo into build/rust-pathfinding).
// RUST_PFGEOM / RUST_PATHFINDING make the ported functions cpp_* and modern/rust_pfgeom.cpp / rust_pathfinding.cpp
// define the public names, forwarding to the Rust; --rust-check (RUST_PFGEOM_CHECK, RUST_PATHFINDING_CHECK) runs both
// sides, returns the C++ result and logs differences and per-function counters to experimental.log. --rust means
// every ported module. Own output folders (<dir>-rust, <dir>-rustcheck) and exe names, so the normal player build is
// untouched.
// --retire M (round 6, the retirement pilot, 2026-12-16; src/rust/notes/retire.md): a --rust build without module M's
// C++. It defines RUST_<M>_RETIRED, under which the module's unit compiles none of its ported functions (no cpp_*
// reference copies) and its glue no forwarders and no check code; the public names the rest of the game calls are
// linked straight to the Rust exports by lld's /alternatename (RETIRE[M].aliases), and the address table gets their
// rows from the Rust names. Implies --rust; not with --rust-check (a retired module has no C++ to compare with). Own
// output folder and exe name (suffix -rust-retire-<m>), so no other build changes. The module is then checked across
// two exes: this one against the settled reference build (--define SETTLE_UNINIT).
const RETIRE = {
  khosani_lab: {
    define: "RUST_KHOSANI_LAB_RETIRED",
    // [qualified name as lld's map lists it, Itanium-mangled symbol the C++ callers use, Rust export]
    aliases: [
      ["ls_khosanilab_init", "_Z18ls_khosanilab_initv", "rs_ls_khosanilab_init"],
      ["ls_khosanilab_frame", "_Z19ls_khosanilab_framev", "rs_ls_khosanilab_frame"],
      ["ls_khosanilab_leave", "_Z19ls_khosanilab_leavev", "rs_ls_khosanilab_leave"],
      ["ls_khosanilab_use", "_Z17ls_khosanilab_usePKc", "rs_ls_khosanilab_use"],
      ["ls_khosanilab_puzzle_idle_path", "_Z30ls_khosanilab_puzzle_idle_pathv", "rs_ls_khosanilab_puzzle_idle_path"],
      ["ls_khosanilab_puzzle_clear_paths", "_Z32ls_khosanilab_puzzle_clear_pathsv", "rs_ls_khosanilab_puzzle_clear_paths"],
      ["ls_khosanilab_puzzle_build_grid", "_Z31ls_khosanilab_puzzle_build_gridv", "rs_ls_khosanilab_puzzle_build_grid"],
    ],
  },
};
const retireName = opt("--retire"), retire = retireName ? RETIRE[retireName] : null;
if (retireName && !retire) { console.error(`--retire: unknown module ${retireName} (${Object.keys(RETIRE).join(", ")})`); process.exit(2); }
if (retire && flag("--rust-check")) { console.error("--retire cannot go with --rust-check (the retired module has no C++ to compare)"); process.exit(2); }
const rustCheck = flag("--rust-check"), rust = rustCheck || flag("--rust") || !!retire;
if (rust && !x64) { console.error("--rust / --rust-check need --compiler clang --arch x64 (the Rust port is 64-bit only)"); process.exit(2); }
// Round 1 of the parallel port (2026-12-13): one define pair per module slot; each module's files are its own.
const RUST_MODULES = ["PFGEOM", "PATHFINDING", "COMBAT", "GHOST_RIDER", "CAMERA", "MATRIX", "KHOSANI_LAB", "LOCALIZE", "PARTY_INVENTORY", "AI_THINK", "GAMETARGET", "PHOENIX", "AI", "AI_COMBAT", "AI_MOVE", "BOSS_AI", "SERPENT", "TIGER", "SMALL_BOSSES", "PLAYER", "ITEMS", "VECQUAT", "CHARACTER_INSTANCE", "OBJECTS", "AI_GROUPS", "CHARACTERS", "AVOIDANCE", "GOALS_DOORS", "SPELLS", "GAMEPLAY", "PYRUL_MACHIVAL", "LATE_BOSSES", "TENTACLE", "EVIL_JOSEPH", "SKELETON", "CUTSCENE", "CHARACTERINFO", "VISIBILITY_STATES", "CONVERSATION", "FX", "EFFECT_MEM", "VFX", "PARSE_STRINGS", "CA_MESH", "MAINMENU", "REGISTRY", "LS_CORE", "LS_COMMON", "LS_LENELE", "LS_WORLD", "LS_IONA", "LS_WOLONG", "LS_TEMPLES", "HARNESS", "UI_SCREENS", "GAME_MISC", "ENGINE_MISC", "VFILE", "FILES", "MEM_TIME", "INPUT_OS", "UI_GADGET", "UI_WIDGETS"];  // round 2: 2026-12-13; round 3: 2026-12-14; round 4 and 5: 2026-12-15; round 6: 2026-12-16; round 7: 2026-12-16
if (rust) defines.push(...RUST_MODULES.map((m) => "RUST_" + m), ...(rustCheck ? RUST_MODULES.map((m) => "RUST_" + m + "_CHECK") : []));
if (retire) defines.push(retire.define);
// --profile-units U1,U2 (2026-12-13, round 2 of the Rust port; 64-bit clang only): the listed units (paths as in
// vc6-matches.txt, e.g. game/gametarget.cpp) are compiled with clang's source-based coverage
// (-fprofile-instr-generate -fcoverage-mapping) and the exe links the profile runtime; it writes a .profraw at a normal
// exit (LLVM_PROFILE_FILE names it). llvm-profdata merge + llvm-cov report/export -object EXE give per-function and
// per-branch reach. Own output folder and exe name (suffix -prof), so no other build changes.
const profileUnits = opt("--profile-units") ? opt("--profile-units").split(",").map((u) => u.trim().replace(/\\/g, "/")).filter(Boolean) : [];
if (profileUnits.length && !x64) { console.error("--profile-units needs --compiler clang --arch x64"); process.exit(2); }
const profileFlags = ["-fprofile-instr-generate", "-fcoverage-mapping"];
const rustSuffix = (rustCheck ? "-rustcheck" : rust ? "-rust" : "") + (retire ? `-retire-${retireName}` : "") + (profileUnits.length ? "-prof" : "");
// VULKAN_SDK: see the in-source host below (the Vulkan back end, L4).
const vulkanSdk = x64 && process.env.VULKAN_SDK && existsSync(join(process.env.VULKAN_SDK, "Include", "vulkan", "vulkan.h")) ? process.env.VULKAN_SDK : null;
const exeName = config.name + (useClang ? "-clang" : "") + (x64 ? "-x64" : "") + rustSuffix;
// VC6 is needed for every build but the 64-bit one, which uses llvm-mingw's headers and libraries only (so it builds
// on a machine without VC6, such as CI; 2026-11-03).
const VC = process.env.VC6_DIR || (x64 ? "" : undefined);
if (!x64 && (!VC || !existsSync(join(VC, "BIN", "CL.EXE")))) {
  console.error("VC6_DIR is not set, or has no BIN\\CL.EXE: set it to the VC98 folder of Visual C++ 6.0.");
  process.exit(2);
}
const out = resolve(opt("--out", join(repo, "build", config.dir + (useClang ? "-clang" : "") + (x64 ? "-x64" : "") + rustSuffix)));
const objDir = join(out, "obj");
mkdirSync(objDir, { recursive: true });
const src = join(repo, "src", "decomp");
const env = { ...process.env, INCLUDE: `${process.env.DECOMP_INCLUDE || join(src, "include")};${join(VC, "INCLUDE")}`, LIB: join(VC, "LIB"), PATH: `${join(VC, "BIN")};${process.env.PATH}` };
const run = (exe, argv, cwd = out) => {
  try { return execFileSync(join(VC, "BIN", exe), argv, { env, cwd, encoding: "latin1", maxBuffer: 1 << 28 }); }
  catch (e) { return (e.stdout || "") + (e.stderr || "") + `\n(exit ${e.status})`; }
};

// clang: x87 maths as VC6 (no SSE), no strict aliasing (the decompiled code reads memory through other types), no C++
// exceptions (the game throws none; clang's MSVC exception tables need a newer runtime than VC6's), SEH kept. Two
// VC6 extensions the matching source relies on are accepted: the address of a temporary (D15902), a narrowing case
// value (gr_font.cpp). A function that falls off its end is an error: the two the matching source has (D15400,
// D21001) return their VC6 value under __clang__.
// Warnings: -Wall -Wextra without the classes that only report the decompiled style (unused names, signed/unsigned
// compares, the VC6 headers' upper-case file names). Each unit's warnings go to <obj>.warn and the build prints the
// total; rung L2 is done when it is 0.
// x64: -ffp-eval-method=double evaluates float expressions in double until they are stored, as the original's x87
// code does at the C runtime's 53-bit precision (FLT_EVAL_METHOD 1). Without it SSE rounds every float product, and
// e.g. the shop's (int)(20 * 0.7f) became 14 instead of 13 (docs/future/modern-port.md, 2026-10-26).
const clangFlags = [...(x64 ? ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double"]
  : ["--target=i686-pc-windows-msvc", "-fms-extensions", "-fms-compatibility", "-fms-compatibility-version=12.0", "-march=pentiumpro", "-mfpmath=387"]),
  "-fno-strict-aliasing", "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2",
  "-Wall", "-Wextra", "-Wno-unused-variable", "-Wno-unused-parameter", "-Wno-unused-but-set-variable", "-Wno-unused-function",
  "-Wno-unknown-pragmas", "-Wno-missing-field-initializers", "-Wno-sign-compare", "-Wno-nonportable-include-path",
  "-Wno-error=address-of-temporary", "-Wno-c++11-narrowing", "-Werror=return-type", "-D_MT", "-D_WIN32", "-DWIN32",
  ...(x64 ? [] : ["-isystem", join(VC, "INCLUDE")])];
const runClang = (cpp, obj, extraDefs, includes, extraFlags = []) => {
  const r = spawnSync(join(CLANG, cpp.endsWith(".c") ? "clang.exe" : "clang++.exe"),
    [...clangFlags, ...extraFlags, ...(cpp.endsWith(".c") ? [] : ["-std=c++14"]), ...extraDefs.map((d) => `-D${d}`), ...includes.flatMap((i) => ["-I", i]), "-c", cpp, "-o", obj],
    { cwd: out, encoding: "latin1", maxBuffer: 1 << 28 });
  const text = (r.stdout || "") + (r.stderr || "");
  writeFileSync(obj + ".warn", text.split(/\r?\n/).filter((l) => /warning:/.test(l)).join("\n"));
  return r.status === 0 ? "" : text + `\n(exit ${r.status})`;
};
const decompIncludes = () => [process.env.DECOMP_INCLUDE || join(src, "include"), join(process.env.DECOMP_INCLUDE || join(src, "include"), "vsdk")];
const flags = new Map();
for (const l of readFileSync(join(src, "vc6-flags.txt"), "latin1").split(/\r?\n/)) {
  if (!l || l.startsWith("#")) continue;
  const i = l.indexOf(" ");
  flags.set(l.slice(0, i), l.slice(i + 1).trim());
}
const units = [...new Set(readFileSync(join(src, "vc6-matches.txt"), "latin1").split(/\r?\n/).filter(Boolean).map((l) => l.split(" ")[0]))];
const unknownProfile = profileUnits.filter((u) => !units.includes(u));
if (unknownProfile.length) { console.error(`--profile-units: not a unit of vc6-matches.txt: ${unknownProfile.join(", ")}`); process.exit(2); }
const objs = [];
let compiled = 0, failed = 0;
// The clang flags count as part of the defines: a changed flag (e.g. -ffp-eval-method) must recompile every unit.
const definesFile = join(out, "defines.txt"),
  definesNow = defines.slice().sort().join(" ") + (useClang ? ` | ${clangFlags.join(" ")}` : "") + (vulkanSdk ? ` | Vulkan ${vulkanSdk}` : "")
    + (profileUnits.length ? ` | profile ${profileUnits.join(",")}` : "");
const definesChanged = !existsSync(definesFile) || readFileSync(definesFile, "latin1").trim() !== definesNow;
if (definesChanged) console.log(`defines changed (now "${definesNow}"): recompiling every unit`);
// A source counts with the headers it includes, directly or through other headers (2026-11-03; before, a header change
// needed --recompile): each #include "x" / <x> is looked up next to the including file, then in the decomp include
// folders; names found in neither (the compilers' own headers) are skipped. Conditional includes all count.
const headerNewest = new Map();
const newestWithIncludes = (file, visiting = new Set()) => {
  if (headerNewest.has(file)) return headerNewest.get(file);
  let newest = statSync(file).mtimeMs;
  if (visiting.has(file)) return newest;
  visiting.add(file);
  for (const m of readFileSync(file, "latin1").matchAll(/^\s*#\s*include\s*[<"]([^>"]+)[>"]/gm)) {
    const hit = [dirname(file), ...decompIncludes()].map((d) => join(d, m[1])).find((p) => existsSync(p));
    if (hit) newest = Math.max(newest, newestWithIncludes(hit, visiting));
  }
  visiting.delete(file);
  headerNewest.set(file, newest);
  return newest;
};
const fresh = (obj, source) => existsSync(obj) && !flag("--recompile") && !definesChanged && statSync(obj).mtimeMs >= newestWithIncludes(source);
// --mix FILE (clang builds, for bisecting a clang-only behaviour): only the units listed in FILE (one per line, as in
// vc6-matches.txt) are clang's; every other unit links the VC6 object of the same configuration's VC6 build
// (build/<folder>/obj, which must be built and current). Both follow the MSVC ABI with VC6's runtime, so they link.
const mixFile = opt("--mix");
const mixSet = mixFile ? new Set(readFileSync(mixFile, "latin1").split(/\r?\n/).map((l) => l.trim()).filter(Boolean)) : null;
if (mixSet && (!useClang || x64)) { console.error("--mix needs --compiler clang (32-bit)"); process.exit(2); }
for (const u of units) {
  const stem = u.replace(/[\/\\]/g, "_").replace(/\.cpp$/, ".obj");
  if (mixSet && !mixSet.has(u)) {
    objs.push(join(repo, "build", config.dir, "obj", stem));
    continue;
  }
  const cpp = join(src, u), obj = join(objDir, stem);
  objs.push(obj);
  if (fresh(obj, cpp)) continue;
  const f = (flags.get(u) ?? "/O2 /GX /MT").split(/\s+/);
  const text = useClang ? runClang(cpp, obj, defines, decompIncludes(), profileUnits.includes(u) ? profileFlags : [])
    : run("CL.EXE", ["/nologo", "/c", ...f, ...defines.map((d) => `/D${d}`), `/Fo${obj}`, cpp]);
  compiled++;
  if (/error C\d+|error:|\(exit/.test(text)) { failed++; console.log(`compile failed: ${u}\n${text.split("\n").filter((x) => /error/.test(x)).slice(0, 5).join("\n")}`); }
}
// The fixed and experimental builds' feature units (src/decomp/experimental/*.cpp, docs/experimental-build.md): not
// part of Sum.exe, so not in vc6-matches.txt; compiled with FIXED_BUILD (autosave.cpp's body is EXPERIMENTAL_BUILD only).
if (defines.includes("FIXED_BUILD")) {
  const xdir = join(src, "experimental");
  for (const f of existsSync(xdir) ? readdirSync(xdir).filter((n) => n.endsWith(".cpp")).sort() : []) {
    const cpp = join(xdir, f), obj = join(objDir, "experimental_" + f.replace(/\.cpp$/, ".obj"));
    objs.push(obj);
    if (fresh(obj, cpp)) continue;
    const text = useClang ? runClang(cpp, obj, defines, decompIncludes())
      : run("CL.EXE", ["/nologo", "/c", "/O2", "/GX", "/MT", ...defines.map((d) => `/D${d}`), `/Fo${obj}`, cpp]);
    compiled++;
    if (/error C\d+|error:|\(exit/.test(text)) { failed++; console.log(`compile failed: experimental/${f}\n${text.split("\n").filter((x) => /error/.test(x)).slice(0, 5).join("\n")}`); }
  }
}
// The in-source host (src/decomp/modern/*.cpp, docs/future/modern-port.md rung L3b): what SummonerFix gives a
// rebuilt exe, for when it is not there. Not part of Sum.exe; compiled only into the clang builds (MODERN_BUILD).
// FFMPEG_DIR (x64): the folder of an FFmpeg shared build (its include\ is used by modern/bink.cpp, the movies; the
// DLLs go beside the exe at run time). Without it the 64-bit build plays no movies.
const ffmpegInclude = x64 && process.env.FFMPEG_DIR ? join(process.env.FFMPEG_DIR, "include") : null;
if (x64) console.log(ffmpegInclude ? `movies: FFmpeg headers from ${ffmpegInclude}` : "movies: no FFMPEG_DIR, so no movies in the 64-bit build");
// VULKAN_SDK (x64): the LunarG Vulkan SDK (docs/future/vulkan-renderer.md, rung L4). Its Include\ is used by the
// Vulkan back end (modern/vk_*.cpp, MODERN_VULKAN) and its glslc compiles modern/shaders/* to SPIR-V, embedded in the
// exe through <obj>/gen/vk_shaders.h. vulkan-1.dll comes with the graphics driver and is loaded at run time. Without
// the SDK the back end is not built and [Display] Renderer=Vulkan falls back to OpenGL. The shaders' #include files
// (modern/shaders/fsr/, AMD's FSR 1) are not tracked here: after changing one, build with --recompile.
const genDir = join(objDir, "gen");
let shadersNewest = 0;
if (x64) console.log(vulkanSdk ? `Vulkan: SDK ${vulkanSdk}` : "Vulkan: no VULKAN_SDK, so no Vulkan renderer in the 64-bit build");
if (vulkanSdk && defines.includes("MODERN_BUILD")) {
  const sdir = join(src, "modern", "shaders");
  const shaders = existsSync(sdir) ? readdirSync(sdir).filter((n) => /\.(vert|frag)$/.test(n)).sort() : [];
  mkdirSync(genDir, { recursive: true });
  const header = ["// Generated by tools/link-build.mjs from src/decomp/modern/shaders (glslc -mfmt=num). Do not edit.", ""];
  for (const s of shaders) {
    const glsl = join(sdir, s), inc = join(genDir, s.replace(".", "_") + ".inc");
    shadersNewest = Math.max(shadersNewest, statSync(glsl).mtimeMs);
    if (!existsSync(inc) || statSync(inc).mtimeMs < statSync(glsl).mtimeMs || flag("--recompile")) {
      const r = spawnSync(join(vulkanSdk, "Bin", "glslc.exe"), ["-O", "--target-env=vulkan1.2", "-mfmt=num", "-o", inc, glsl], { encoding: "latin1" });
      if (r.status) { failed++; console.log(`shader failed: ${s}\n${(r.stdout || "") + (r.stderr || "")}`); continue; }
      compiled++;
    }
    const id = "vk_spv_" + s.replace(".", "_");
    header.push(`static const unsigned int ${id}[] = {`, `#include "${s.replace(".", "_")}.inc"`, "};");
  }
  const text = header.join("\n") + "\n";
  const hfile = join(genDir, "vk_shaders.h");
  if (!existsSync(hfile) || readFileSync(hfile, "latin1") !== text) writeFileSync(hfile, text);
  shadersNewest = Math.max(shadersNewest, statSync(hfile).mtimeMs);
}
if (defines.includes("MODERN_BUILD")) {
  const mdir = join(src, "modern");
  const vkIncludes = vulkanSdk ? [join(vulkanSdk, "Include"), genDir] : [];
  for (const f of existsSync(mdir) ? readdirSync(mdir).filter((n) => n.endsWith(".cpp")).sort() : []) {
    const cpp = join(mdir, f), obj = join(objDir, "modern_" + f.replace(/\.cpp$/, ".obj"));
    objs.push(obj);
    const vk = /^vk_/.test(f);
    if (fresh(obj, cpp) && !(f === "bink.cpp" && flag("--recompile")) && !(vk && statSync(obj).mtimeMs < shadersNewest)) continue;
    const text = runClang(cpp, obj, [...defines, ...(vk && vulkanSdk ? ["MODERN_VULKAN"] : [])],
      [...decompIncludes(), ...(ffmpegInclude ? [ffmpegInclude] : []), ...(vk ? vkIncludes : [])]);
    compiled++;
    if (/error:|\(exit/.test(text)) { failed++; console.log(`compile failed: modern/${f}\n${text.split("\n").filter((x) => /error/.test(x)).slice(0, 5).join("\n")}`); }
  }
}
// libjpeg 6b (Sum.exe links it statically): built from the IJG source when it is in third_party/jpeg6b/jpeg-6b
// (jpegsrc.v6b.tar.gz, not in the repository; docs/reference/sources.md), its common and compression objects as
// the IJG's makefile.vc lists them, with jconfig.vc as jconfig.h. Without it the no-op stub is linked.
// jconfig.vc's boolean is unsigned char; Sum.exe's library was built with jmorecfg.h's int boolean (its compress
// object is 0x178 bytes with dct_method at +0xc4, jpeg_write_file 0x5565e0), and so is jpeg_min.h. With the
// unsigned char boolean the library's object is 0x168 bytes, jpeg_CreateCompress's size check fails and libjpeg's
// error_exit ends the process (Print Screen wrote an empty file in every rebuilt exe until 2026-11-10,
// docs/future/modern-port.md). A changed jconfig.h recompiles the library.
const jpegSrc = resolve(opt("--jpeg", join(repo, "third_party", "jpeg6b", "jpeg-6b")));
const jpegObjs = ["jcomapi", "jutils", "jerror", "jmemmgr", "jmemnobs", "jcapimin", "jcapistd", "jctrans", "jcparam",
  "jdatadst", "jcinit", "jcmaster", "jcmarker", "jcmainct", "jcprepct", "jccoefct", "jccolor", "jcsample", "jchuff",
  "jcphuff", "jcdctmgr", "jfdctfst", "jfdctflt", "jfdctint"];
const haveJpeg = existsSync(join(jpegSrc, "jcapimin.c"));
const stubs = x64 ? ["x64_stubs.c"] : ["dx7guids.c"];   // x64: llvm-mingw's libdxguid has the GUIDs
if (haveJpeg) {
  const jdir = join(out, "jpeg");
  mkdirSync(jdir, { recursive: true });
  const jvc = readFileSync(join(jpegSrc, "jconfig.vc"), "latin1");
  const jconfig = jvc.replace("typedef unsigned char boolean;", "typedef int boolean;\t/* Sum.exe's libjpeg: int (link-build.mjs) */");
  if (jconfig === jvc) throw new Error("jconfig.vc: the boolean typedef was not found");
  const jcfgFile = join(jdir, "jconfig.h");
  if (!existsSync(jcfgFile) || readFileSync(jcfgFile, "latin1") !== jconfig) writeFileSync(jcfgFile, jconfig, "latin1");
  const jcfgTime = statSync(jcfgFile).mtimeMs;
  const jenv = { ...env, INCLUDE: `${jdir};${jpegSrc};${join(VC, "INCLUDE")}` };
  for (const n of jpegObjs) {
    const obj = join(jdir, n + ".obj");
    objs.push(obj);
    if (fresh(obj, join(jpegSrc, n + ".c")) && statSync(obj).mtimeMs >= jcfgTime) continue;
    if (x64) { const t = runClang(join(jpegSrc, n + ".c"), obj, [], [jdir, jpegSrc]); if (t) { failed++; console.log(`libjpeg compile failed: ${n}.c\n${t}`); } continue; }
    try { execFileSync(join(VC, "BIN", "CL.EXE"), ["/nologo", "/c", "/O2", "/MT", `/Fo${obj}`, join(jpegSrc, n + ".c")], { env: jenv, cwd: jdir, encoding: "latin1" }); }
    catch (e) { failed++; console.log(`libjpeg compile failed: ${n}.c\n${e.stdout}`); }
  }
} else {
  stubs.push("jpeg_stub.c");
  console.log("libjpeg 6b source not found: linking the no-op stub (JPEG screenshots write nothing)");
}
// Link support: plain C files; the import-library stubs become DLLs only for their .lib.
const support = join(repo, "src", "link");
for (const c of stubs) {
  const obj = join(objDir, c.replace(/\.c$/, ".obj"));
  objs.push(obj);
  if (fresh(obj, join(support, c))) continue;
  if (x64) { const t = runClang(join(support, c), obj, [], []); if (t) { failed++; console.log(`compile failed: ${c}\n${t}`); } }
  else run("CL.EXE", ["/nologo", "/c", "/O2", "/MT", `/Fo${obj}`, join(support, c)]);
}
if (useClang) {
  const obj = join(objDir, "clang_support.obj"), cpp = join(support, "clang_support.cpp");
  objs.push(obj);
  if (!fresh(obj, cpp)) { const t = runClang(cpp, obj, [], []); if (t) { failed++; console.log(`compile failed: clang_support.cpp\n${t}`); } }
}
const stubDir = join(out, "stubs");
mkdirSync(stubDir, { recursive: true });
if (x64) {
  // nothing: the Bink and EAX import libraries are VC6-built 32-bit stubs; x64_stubs.c stands in for both
} else if (!existsSync(join(stubDir, "binkw32.lib")) || flag("--recompile"))
  run("CL.EXE", ["/nologo", "/LD", join(support, "binkw32.c"), "/link", "/NOENTRY", "/NODEFAULTLIB", "/OUT:binkw32.dll"], stubDir);
if (!x64 && (!existsSync(join(stubDir, "EAX.lib")) || flag("--recompile"))) {
  // CL passes /link options on unquoted, so the .def goes next to the stub under a relative name.
  writeFileSync(join(stubDir, "eax.def"), readFileSync(join(support, "eax.def")));
  run("CL.EXE", ["/nologo", "/LD", join(support, "eax.c"), "/link", "/NOENTRY", "/NODEFAULTLIB", "/DEF:eax.def", "/OUT:EAX.DLL"], stubDir);
}

// The Rust pilot's static library goes after the objects (cargo rebuilds it only when its sources changed).
if (rust) { objs.push(cargoBuildRust(repo)); console.log(`Rust: ${objs[objs.length - 1]}${rustCheck ? " (check mode)" : ""}`); }
writeFileSync(join(out, "objs.rsp"), objs.map((o) => `"${o}"`).join("\r\n") + "\r\n");
const libs = ["kernel32.lib", "user32.lib", "gdi32.lib", "winmm.lib", "advapi32.lib", "shell32.lib", "ole32.lib", "wsock32.lib",
  "ddraw.lib", "dsound.lib", "dinput.lib", "dxguid.lib", "opengl32.lib", "glu32.lib", "comdlg32.lib", "version.lib", "rasapi32.lib",
  "wininet.lib", "msacm32.lib", join(stubDir, "binkw32.lib"), join(stubDir, "EAX.lib")];
const linkArgs = ["/nologo", `/OUT:${exeName}.exe`, `/MAP:${exeName}.map`, "/SUBSYSTEM:WINDOWS", "/OPT:REF", "/OPT:ICF",
  ...(flag("--force") ? ["/FORCE:UNRESOLVED"] : []), "@objs.rsp", ...libs];
let text;
if (x64) {
  // The clang driver links with lld in its MinGW mode against llvm-mingw's 64-bit runtime and import libraries.
  const mingwLibs = ["user32", "gdi32", "winmm", "advapi32", "shell32", "ole32", "wsock32", "ddraw", "dsound", "dinput",
    "dxguid", "opengl32", "glu32", "comdlg32", "version", "rasapi32", "wininet", "msacm32", "winmm"].map((l) => `-l${l}`);
  writeFileSync(join(out, "objs-x64.rsp"), objs.map((o) => `"${o.replace(/\\/g, "/")}"`).join("\n") + "\n");
  const r = spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-mwindows", "-static", "-o", `${exeName}.exe`,
    "@objs-x64.rsp", ...mingwLibs, ...(retire ? retire.aliases.map(([, sym, rs]) => `-Wl,-Xlink=-alternatename:${sym}=${rs}`) : []), `-Wl,-Map=${exeName}.map`, "-Wl,--image-base,0x400000", "-Wl,-Xlink=-largeaddressaware:no", "-Wl,-Xlink=-highentropyva:no", ...(profileUnits.length ? ["-fprofile-instr-generate"] : []),
    ...(flag("--force") ? ["-Wl,--unresolved-symbols=ignore-all"] : [])],
    { cwd: out, encoding: "latin1", maxBuffer: 1 << 28 });
  text = (r.stdout || "") + (r.stderr || "") + (r.status ? `\n(exit ${r.status})` : "");
  // Not large-address aware (and no high-entropy ASLR): Windows then keeps the exe, its heap, stacks and every later
  // allocation below 2 GB, so the 4-byte PTR32 fields of the relocated file formats (vsdk.h) hold any address the
  // game makes. lld's MinGW driver has no flag of its own for it, but -Xlink passes lld's COFF switches (found by the
  // round-5 spike, 2026-12-15; this comment said "no switch" before). The PE header's flags are also cleared and then
  // checked here: on 2026-12-15 the header write failed with EBUSY (the new exe held, probably by a virus scan), the
  // exe stayed large-address aware, and every --rust exe of that build crashed at the save load (pointers above 4 GB
  // cut by the PTR32 fields). Now a held file is retried, and an exe whose flags are still set ends the build.
  const exePath = join(out, `${exeName}.exe`);
  if (!r.status && existsSync(exePath)) {
    const flagsSet = (pe) => { const at = pe.readUInt32LE(0x3c);
      return (pe.readUInt16LE(at + 0x16) & 0x20) | (pe.readUInt16LE(at + 24 + 70) & 0x20); };
    let err = null;
    for (let i = 0; i < 20; i++) {
      try {
        const pe = readFileSync(exePath), at = pe.readUInt32LE(0x3c);
        if (flagsSet(pe)) {
          pe.writeUInt16LE(pe.readUInt16LE(at + 0x16) & ~0x20, at + 0x16);   // IMAGE_FILE_LARGE_ADDRESS_AWARE
          pe.writeUInt16LE(pe.readUInt16LE(at + 24 + 70) & ~0x20, at + 24 + 70);   // IMAGE_DLLCHARACTERISTICS_HIGH_ENTROPY_VA
          writeFileSync(exePath, pe);
        }
        if (!flagsSet(readFileSync(exePath))) { err = null; break; }
        err = new Error("the flags are still set after the write");
      } catch (e) { err = e; }
      Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 500);   // the file may be held for a moment
    }
    if (err) {
      console.error(`link-build: ${exeName}.exe is still large-address aware or high-entropy (${err.message}); ` +
        "it would crash once the heap goes above 4 GB. Rebuild when the file is free.");
      process.exit(1);
    }
  }
} else if (useClang) {
  // lld in MSVC mode, VC6's libraries; /SAFESEH:NO because VC6's objects carry no SafeSEH tables.
  try { text = execFileSync(join(CLANG, "ld.lld.exe"), ["-flavor", "link", ...linkArgs, `/LIBPATH:${join(VC, "LIB")}`, "/SAFESEH:NO", "/ENTRY:WinMainCRTStartup",
    // lld loads library members in reference order: without this, LIBCMT's console startup (crt0.obj) comes in first
    // for __amsg_exit and then clashes with the WinMain one (wincrt0.obj), which VC6's linker resolves first.
    "/INCLUDE:_WinMainCRTStartup",
    // lld turns on ASLR by default; the exe must load at 0x400000 as VC6's does (the address table, SummonerFix).
    "/DYNAMICBASE:NO", "/FIXED",
    // VC6 kept string literals writable, and the original wrote into one (localize_set_string rewrote "NULL Format
    // String"; MODERN_BUILD passes a copy since rung L2). --writable-literals merges .rdata into .data as before,
    // for a writer not found yet; without it a write into a literal faults where it happens.
    ...(flag("--writable-literals") ? ["/MERGE:.rdata=.data"] : [])],
    { cwd: out, encoding: "latin1", maxBuffer: 1 << 28, stdio: ["ignore", "pipe", "pipe"] }); }
  catch (e) { text = (e.stdout || "") + (e.stderr || "") + `\n(exit ${e.status})`; }
} else text = run("LINK.EXE", linkArgs);
writeFileSync(join(out, "link.txt"), text);
const names = (re) => [...new Set([...text.matchAll(re)].map((m) => m[1]))].sort();
const unres = useClang ? names(/undefined symbol: ([^\r\n]+)/g) : names(/unresolved external symbol (?:"[^"]*" \()?([^\s)"]+)/g);
const multi = useClang ? names(/duplicate symbol: ([^\r\n]+)/g) : names(/LNK(?:2005|4006): "?(?:[^"]*" \()?([^\s)"]+)/g);
console.log(`${units.length} units (${compiled} compiled, ${failed} failed); unresolved ${unres.length}; multiply defined ${multi.length}`);
if (useClang) {
  // Every object's warnings (a header's warning once), into warnings.txt.
  const warns = [...new Set(objs.filter((o) => existsSync(o + ".warn")).flatMap((o) => readFileSync(o + ".warn", "latin1").split("\n").filter(Boolean)))].sort();
  writeFileSync(join(out, "warnings.txt"), warns.join("\n") + "\n");
  console.log(`clang warnings: ${warns.length} (warnings.txt)`);
}
for (const n of unres) console.log(`  unresolved ${n}`);
for (const n of multi) console.log(`  multiple ${n}`);
const exe = join(out, `${exeName}.exe`);

// The address table SummonerFix's agent mode uses in the rebuilt exe (src/summonerfix/rebuilt.c): Sum.exe address,
// size (up to the next sum.symbols entry) and the rebuilt address of every symbol both builds know, joined through
// the names hybrid-build resolved (build/hybrid-all/hybrid-addrs.txt; run a full hybrid build first).
const dump = join(repo, "build", "hybrid-all", "hybrid-addrs.txt");
const mapPath = join(out, `${exeName}.map`);
if (x64 && existsSync(dump) && existsSync(mapPath)) {
  // The x64 exe's table, for the in-source agent mode (src/decomp/modern/; peek, poke and the call commands take
  // Sum.exe addresses). lld's MinGW map lists demangled names ("quicksave()", "vfx_base::relocate_node(char*,
  // char*)", plain data names) at offsets from the image base; hybrid-build's names are MSVC-mangled. Both are reduced
  // to the qualified name without the parameter list, and only names that occur once on each side are joined.
  // Addresses are written against the preferred base 0x400000; the agent adds the actual load offset.
  const byQual = new Map();
  for (const l of readFileSync(mapPath, "latin1").split(/\r?\n/)) {
    const m = /^([0-9a-f]{8}) 00000000 +0 +(.+)$/.exec(l);
    if (!m || m[2].startsWith(".") || m[2].includes("/")) continue;
    const q = m[2].replace(/\(.*$/, "").trim(), va = 0x400000 + parseInt(m[1], 16);
    byQual.set(q, byQual.has(q) && byQual.get(q) !== va ? null : va);
  }
  // --retire: a retired module's public names exist only as /alternatename aliases, which the map does not list; their
  // rows (callstr, callt ...) take the Rust export's address.
  if (retire) for (const [q, , rs] of retire.aliases) if (!byQual.has(q) && byQual.get(rs) != null) byQual.set(q, byQual.get(rs));
  // ?name@Scope@Outer@@... -> Outer::Scope::name; ??0X@@ / ??1X@@ -> X::X / X::~X; other special names are skipped.
  const msvcQual = (n) => {
    let special = null, s = n;
    if (s.startsWith("??0")) { special = "ctor"; s = s.slice(3); } else if (s.startsWith("??1")) { special = "dtor"; s = s.slice(3); }
    else if (s.startsWith("?") && !s.startsWith("??") && !s.startsWith("?$")) s = s.slice(1); else return null;
    const end = s.indexOf("@@");
    if (end < 0 || s.slice(0, end).includes("?$")) return null;
    const parts = s.slice(0, end).split("@").reverse();
    if (special) { const cls = parts[parts.length - 1]; parts.push(special === "ctor" ? cls : `~${cls}`); }
    return parts.join("::");
  };
  const starts = readFileSync(join(repo, "symbols", "sum.symbols"), "latin1").split(/\r?\n/).map((l) => /^0x([0-9a-f]+)\s/i.exec(l)).filter(Boolean)
    .map((m) => parseInt(m[1], 16)).sort((a, b) => a - b);
  const nextStart = (a) => { let lo = 0, hi = starts.length; while (lo < hi) { const mid = (lo + hi) >> 1; if (starts[mid] <= a) lo = mid + 1; else hi = mid; } return starts[lo] ?? a + 4; };
  const rows = new Map();
  for (const l of readFileSync(dump, "latin1").split(/\r?\n/)) {
    const [name, stem, a] = l.split("\t");
    if (!name || stem) continue;   // file statics are not in the map
    const q = /^[A-Za-z_]/.test(name) ? name : msvcQual(name);   // C names are unmangled on both sides
    const va = q ? byQual.get(q) : null, orig = parseInt(a, 16);
    if (va == null || rows.has(orig)) continue;
    rows.set(orig, va);
  }
  const sorted = [...rows].sort((x, y) => x[0] - y[0]);
  const lines = sorted.map(([o, v], i) => { const next = i + 1 < sorted.length ? sorted[i + 1][0] : o + 4; const size = o < 0x57db40 ? nextStart(o) - o : next - o; return `${o.toString(16)} ${size.toString(16)} ${v.toString(16)}`; });
  writeFileSync(join(out, `${exeName}.addr`), lines.join("\n") + "\n");
  console.log(`address table: ${lines.length} symbols (${exeName}.addr, against base 0x400000)`);
} else if (x64) {
  console.log("no address table: build/hybrid-all/hybrid-addrs.txt missing (run a full hybrid-build first)");
} else if (existsSync(dump) && existsSync(mapPath)) {
  const pub = new Map(), stat = new Map();
  let statics = false;
  for (const l of readFileSync(mapPath, "latin1").split(/\r?\n/)) {
    if (/Static symbols/.test(l)) statics = true;
    // VC6's LINK writes 8-digit addresses and an "f" for functions; lld's /MAP 16 digits and no "f".
    const m = /^\s*[0-9a-f]{4}:[0-9a-f]{8}\s+(\S+)\s+([0-9a-f]{8,16})\s+(?:f\s+)?(?:i\s+)?(\S+)\s*$/.exec(l);
    if (!m) continue;
    const va = parseInt(m[2], 16), obj = m[3].replace(/^.*:/, "").replace(/\.obj$/i, "");
    if (statics) stat.set(`${m[1]}\t${obj}`, va); else if (!pub.has(m[1])) pub.set(m[1], va);
  }
  // Object stems: link-build names objects <dir>_<stem>; hybrid-build by <stem>.
  const statByStem = new Map();
  for (const [k, va] of stat) { const [n, o] = k.split("\t"); statByStem.set(`${n}\t${o.replace(/^(game|vsdk)_/, "")}`, va); }
  const starts = readFileSync(join(repo, "symbols", "sum.symbols"), "latin1").split(/\r?\n/).map((l) => /^0x([0-9a-f]+)\s/i.exec(l)).filter(Boolean)
    .map((m) => parseInt(m[1], 16)).sort((a, b) => a - b);
  const nextStart = (a) => { let lo = 0, hi = starts.length; while (lo < hi) { const mid = (lo + hi) >> 1; if (starts[mid] <= a) lo = mid + 1; else hi = mid; } return starts[lo] ?? a + 4; };
  // A C++ name whose parameter list changed since the hybrid build wrote the dump (e.g. get_hit_by_spell's last
  // parameter became int, D25504) no longer matches exactly; it is matched by its qualified name without the
  // signature ("?name@Class@@"), when exactly one public symbol has it.
  const bySig = new Map();
  for (const n of pub.keys()) { const m = /^(\?[^@]+@(?:[^@]+@)*@)/.exec(n); if (m) bySig.set(m[1], bySig.has(m[1]) ? null : n); }
  const relaxed = (name) => { const m = /^(\?[^@]+@(?:[^@]+@)*@)/.exec(name); const n = m && bySig.get(m[1]); return n ? pub.get(n) : undefined; };
  const rows = new Map();
  for (const l of readFileSync(dump, "latin1").split(/\r?\n/)) {
    const [name, stem, a] = l.split("\t");
    if (!name) continue;
    const orig = parseInt(a, 16);
    const va = stem ? statByStem.get(`${name}\t${stem}`) : pub.get(name) ?? relaxed(name);
    if (va == null || rows.has(orig)) continue;
    rows.set(orig, va);
  }
  // Size: up to the next row (a struct's fields are not rows of their own), at most up to the next sum.symbols
  // entry that starts a different top-level object is not known here, so code rows use sum.symbols.
  const sorted = [...rows].sort((x, y) => x[0] - y[0]);
  const lines = sorted.map(([o, v], i) => { const next = i + 1 < sorted.length ? sorted[i + 1][0] : o + 4; const size = o < 0x57db40 ? nextStart(o) - o : next - o; return `${o.toString(16)} ${size.toString(16)} ${v.toString(16)}`; });
  writeFileSync(join(out, `${exeName}.addr`), lines.join("\n") + "\n");
  console.log(`address table: ${lines.length} symbols (${exeName}.addr)`);
} else console.log("no address table: build/hybrid-all/hybrid-addrs.txt missing (run a full hybrid-build first)");
console.log(existsSync(exe) && !/fatal error|\(exit [^0]/.test(text) ? `-> ${exe}` : `link failed (${join(out, "link.txt")})`);
if (existsSync(exe) && !/fatal error|\(exit [^0]/.test(text)) writeFileSync(definesFile, definesNow + "\n"); // only after a complete build
// <exe name>.fixes: the SummonerFix [Fixes] keys whose bug this build fixes in its source, from the
// "// FIXED_BUILD: <bug> <key>" markers. SummonerFix (rebuilt.c, RebuiltFixInSource) then leaves those patches out:
// the patch site's first bytes can survive the source fix while the code after it moved.
const fixesPath = join(out, `${exeName}.fixes`);
if (defines.includes("FIXED_BUILD")) {
  const keys = [];
  const walk = (d) => { for (const f of readdirSync(d)) { const p = join(d, f); if (statSync(p).isDirectory()) walk(p); else if (/\.(cpp|h)$/.test(f))
    for (const m of readFileSync(p, "latin1").matchAll(/\/\/\s*(FIXED_BUILD|EXPERIMENTAL_BUILD):\s+(\S+)\s+([A-Za-z0-9]+)/g))
      if (m[1] === "FIXED_BUILD" || defines.includes("EXPERIMENTAL_BUILD")) keys.push(`${m[3]} # ${m[2]} ${p.slice(src.length + 1).replace(/\\/g, "/")}`); } };
  walk(src);
  writeFileSync(fixesPath, keys.sort().join("\n") + (keys.length ? "\n" : ""));
  console.log(`source fixes: ${keys.length} ([Fixes] keys in ${exeName}.fixes)`);
} else if (existsSync(fixesPath)) rmSync(fixesPath);
