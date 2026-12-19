// The differential test of the Rust port's bitmaps module (2026-12-19, round 11; src/rust/notes/bitmaps.md): the 60 ported
// functions of vsdk/bmpman.cpp (the bitmap table), vsdk/targautils.cpp (the picture files) and the JPEG writer, the C++
// reference body against the Rust export: every picture of the game's archives (read-only, from a test folder), then random
// calls over them and over made-up files of every type and fault. See src/rust/pathfinding/src/bitmaps/difftest.cpp.
// Made from tools/rust-gr2d-difftest.mjs (round 10).
//
//   node tools/rust-bitmaps-difftest.mjs [--game DIR] [--cases N (200000)] [--seed S (1)] [--no-run] [--stubs] [--mutate NAME|all] [--check]
//
// --game DIR: the folder with the .vpp archives (default SUMMONER_GAME). Without one only the made-up files are used.
// --mutate NAME: the negative control: the unit is copied into the build folder with one deliberate one-line change in function
// NAME (the table below; never in the source tree), and the test must report a difference of that function (made-up files
// only). --mutate all runs every mutant and prints one line each; exit code 0 only if every one was caught.
// --check: the check build's glue (RUST_BITMAPS_CHECK) on the same calls, through the public names. Passes when it reports no
// difference, and when each planted fault ([Debug] RustBitmapsFault 1 and 2) is reported by it.
//
// The Rust module is compiled alone with rustc (bitmaps/difftest_root.rs), the units with RUST_BITMAPS, the glue for the
// Rust's shims; without --check its other functions are renamed (llvm-objcopy), so the test's own public names, which call the
// C++ bodies, win. libjpeg 6b is compiled from third_party/jpeg6b/jpeg-6b as link-build.mjs does; without it jpeg_write_file is
// not tested (a warning). What nothing here defines is a generated stub (--stubs lists them). Needs CLANG_DIR (llvm-mingw) and
// rustc with the x86_64-pc-windows-gnullvm target. Output: build/bitmaps-difftest. It links an exe: run it through the build lock.
import { mkdirSync, existsSync, writeFileSync, readFileSync, readdirSync } from "node:fs";
import { spawnSync, spawn } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { findCargo, RUST_TARGET } from "./rust-build.mjs";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const opt = (n, d) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : d; };
const CLANG = process.env.CLANG_DIR;
if (!CLANG || !existsSync(join(CLANG, "clang++.exe"))) { console.error("CLANG_DIR is not set (llvm-mingw's bin)"); process.exit(2); }
const out = join(repo, "build", "bitmaps-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const units = { bm: join(src, "vsdk", "bmpman.cpp"), tga: join(src, "vsdk", "targautils.cpp"), jpg: join(src, "vsdk", "unnamed_jpeg_write_0x5565e0.cpp") };

// One deliberate change per ported function: [unit, function, text in its body, replacement]: the first match after its definition.
const MUTANTS = [
  ["bm", "cmd_load_mipmaps", "Load_mipmaps ^= 1;", "Load_mipmaps = 1;"],
  ["bm", "cmd_change_texture_res", "!bm_reduce_textures", "true"],
  ["bm", "bm_calc_num_pixels", "h /= 2;", "h >>= 1;"],
  ["bm", "bm_read_vbm_header", "*format = BM_FORMAT_565;", "*format = BM_FORMAT_88;"],
  ["bm", "bm_set_mark", "e->mark_count++;", "e->mark_count += 2;"],
  ["bm", "bm_release_from_mark", "e->mark_count > 0", "e->mark_count > 1"],
  ["bm", "bm_hash_insert", "i++;", "i += 2;"],
  ["bm", "bm_close", "bm_free_data(bm, true);", "bm_free_data(bm, false);"],
  ["bm", "bm_free_data", "f->data = NULL;", ""],
  ["bm", "bm_handle_to_index", "return bm;", "return bm & 0x1ff;"],
  ["bm", "bm_set_reduce_textures", "bm_set_reduced(e - bm_bitmaps, reduce);", "bm_set_reduced(e - bm_bitmaps, true);"],
  ["bm", "bm_set_reduced", "e->num_levels <= 1", "e->num_levels <= 2"],
  ["bm", "bm_init", "if (bm_inited == true)", "if (bm_inited != true)"],
  ["bm", "bm_free_entry", "e->total_bytes = 0;", ""],
  ["bm", "bm_bytes_per_pixel", "return 3;", "return 4;"],
  ["bm", "bm_bits_per_pixel", "* 8", "* 7"],
  ["bm", "bm_get_num_frames", "* 0.001f", "* 0.0010001f"],
  ["bm", "bm_get_current_frame", "(unsigned int)milliseconds_unpaused", "milliseconds_unpaused"],
  ["bm", "bm_find", "_stricmp(e->name, name) == 0", "strcmp(e->name, name) == 0"],
  ["bm", "bm_hash_name", "(char)tolower(*p)", "(ubyte)tolower(*p)"],
  ["bm", "bm_load", "gr_page_in(bm, 0);", "gr_page_in(bm, 1);"],
  ["bm", "bm_load_internal", "e->path_id = path_id;", "e->path_id = PATH_ANY;"],
  ["bm", "bm_read_header", "strlen(mip_name) > 40", "strlen(mip_name) > 10"],
  ["bm", "bm_get_type_from_ext", "return BM_TYPE_M2V;", "return BM_TYPE_VBM;"],
  ["bm", "bm_alloc_entry", "next->prev = e;", ""],
  ["bm", "bm_alloc_entries", "if (run == 0)", "if (run <= 1)"],
  ["bm", "bm_prefer_vbm", "*handle = bm;\n", "*handle = -1;\n"],
  ["bm", "bm_create_missing", "BM_FORMAT_888, 32, 32", "BM_FORMAT_888, 32, 16"],
  ["bm", "bm_reload", "e->path_id, 1)", "e->path_id, 0)"],
  ["bm", "bm_replace_file", "e->reduced = reduced;", ""],
  ["bm", "bm_is_valid_size", "rh == h", "rh >= h"],
  ["bm", "bm_get_dimensions", "*h = bm_bitmaps[i].height;", "*h = bm_bitmaps[i].width;"],
  ["bm", "bm_get_mipmap_info", "*w = *h = 0;", "*w = *h = *num_pixels = 0;"],
  ["bm", "bm_get_format", ".format;", ".type;"],
  ["bm", "bm_has_alpha", "format == BM_FORMAT_1555", "format == BM_FORMAT_565"],
  ["bm", "bm_get_data", "*palette = e->palette;", "*palette = e->data;"],
  ["bm", "bm_lock", "*palette = (ubyte *)e->palette;", "*palette = (ubyte *)e->data;"],
  ["bm", "bm_lock_tga", "base_name, i + 1);", "base_name, i);"],
  ["bm", "bm_lock_vbm", "s * bpp * 4", "s * bpp * 3"],
  ["bm", "bm_lock_pcx", "!= 0)", "== 0)"],
  ["bm", "bm_lock_m2v", "return true;", "return false;"],
  ["bm", "bm_unlock", "bm_free_data(bm, false);", "bm_free_data(bm, true);"],
  ["bm", "bm_get_filename", "e -= e->num_frames;", "e -= 1;"],
  ["bm", "bm_release", "gr_tcache_free(bm + 1 + i);", "gr_tcache_free(bm + i);"],
  ["bm", "bm_create", "e->reduced = 0;", ""],
  ["bm", "bm_set_preload_on_load", "bm_preload_on_load = on;", "bm_preload_on_load |= on;"],
  ["bm", "imin", "a < b ? a : b", "a < b ? b : a"],
  ["tga", "tga_rle_encode_row", "(dst_bpp == 1) ? 2 : 1", "(dst_bpp <= 2) ? 2 : 1"],
  ["tga", "tga_convert_pixels", "* 4;", "* 8;"],
  ["tga", "bytes_equal", "--n > 0", "--n > 1"],
  ["tga", "tga_read_header", "== 0)\n                opened = true;", "== 1)\n                opened = true;"],
  ["tga", "tga_rle_decode", "i += c + 1;\n            copy_pixels_advance(c + 1", "i += c;\n            copy_pixels_advance(c + 1"],
  ["tga", "copy_pixels_advance", "*src = s + bytes;", "*src = s + n;"],
  ["tga", "tga_read_bitmap", "for (; i < 256; i++)", "for (; i < 255; i++)"],
  ["tga", "pcx_read_header", "header.ymax - header.ymin + 1", "header.ymax + 1"],
  ["tga", "pcx_read_bitmap", "count = c & 0x3f;", "count = c & 0x1f;"],
  ["tga", "m2v_read_header", "& 0xfff", "& 0x7ff"],
  ["tga", "m2v_read_bitmap", "return size;", "return 1;"],
  ["tga", "bm_image_error_string", "strlen(s) + 1", "strlen(s) + 2"],
  ["jpg", "jpeg_write_file", "JDCT_FLOAT", "JDCT_IFAST"],
];
const header = readFileSync(join(src, "include", "engine", "rust", "bitmaps_rust.h"), "utf8");
const FUNCTIONS = [...header.slice(header.indexOf("#define BITMAPS_FUNCTIONS"), header.indexOf("enum {")).matchAll(/X\([A-Z0-9_]+, (\w+)\)/g)].map((m) => m[1]);
for (const f of FUNCTIONS) if (!MUTANTS.some((m) => m[1] === f)) throw new Error(`no mutant for ${f}`);

function mutate(text, [, fn, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const def = new RegExp(`^[A-Za-z_][\\w ]*[ *]${fn}\\([^;{]*\\)\\s*$`, "m").exec(t);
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
const lib = join(out, "libbitmaps.a"), rustDir = join(repo, "src", "rust", "pathfinding", "src", "bitmaps");
tool(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "bitmaps", "--target", RUST_TARGET, "-C", "opt-level=2",
  "-C", "panic=abort", "-C", "codegen-units=1", "-A", "warnings", "-o", lib, join(rustDir, "difftest_root.rs")], "rustc");

// The 64-bit player build's flags (tools/link-build.mjs, clangFlags for x64) and defines, plus the module's.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-Wno-c++11-narrowing", "-D_MT",
  "-D_WIN32", "-DWIN32", ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_BITMAPS"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "vsdk")];
const compile = (u, obj, extra = []) => (tool(join(CLANG, "clang++.exe"), [...flags, ...extra, "-c", u, "-o", obj], `compile ${u}`), obj);

// libjpeg, as link-build.mjs builds it (an int boolean).
const jsrc = join(repo, "third_party", "jpeg6b", "jpeg-6b");
const jpegObjs = [];
if (existsSync(join(jsrc, "jcapimin.c"))) {
  writeFileSync(join(out, "jconfig.h"), readFileSync(join(jsrc, "jconfig.vc"), "latin1").replace("typedef unsigned char boolean;", "typedef int boolean;"), "latin1");
  for (const n of ["jcomapi", "jutils", "jerror", "jmemmgr", "jmemnobs", "jcapimin", "jcapistd", "jctrans", "jcparam", "jdatadst", "jcinit",
    "jcmaster", "jcmarker", "jcmainct", "jcprepct", "jccoefct", "jccolor", "jcsample", "jchuff", "jcphuff", "jcdctmgr", "jfdctfst", "jfdctflt", "jfdctint"]) {
    const o = join(out, `${n}.o`);
    if (!existsSync(o))
      tool(join(CLANG, "clang.exe"), ["--target=x86_64-w64-mingw32", "-O2", "-w", "-std=gnu89", "-I", out, "-I", jsrc, "-c", join(jsrc, `${n}.c`), "-o", o], `libjpeg ${n}.c`);
    jpegObjs.push(o);
  }
} else console.log("WARNING: third_party/jpeg6b is not here: jpeg_write_file is a stub on both sides, its mutant cannot be caught");

const built = {};
const unitObj = {};
function build(changed, tag, checkBuild) {
  const extra = checkBuild ? ["-DRUST_BITMAPS_CHECK", "-DBITMAPS_TEST_CHECK"] : [];
  const kind = checkBuild ? "-check" : "";
  const glueObj = join(out, `rust_bitmaps${kind}.o`), testObj = join(out, `difftest${kind}.o`);
  if (!built[kind]) {
    compile(join(src, "modern", "rust_bitmaps.cpp"), glueObj, extra);
    compile(join(rustDir, "difftest.cpp"), testObj, extra);
    if (!checkBuild) {
      // Every function the glue defines except the shims gets another name, so the test's public names win.
      const nm = tool(join(CLANG, "llvm-nm.exe"), ["--defined-only", glueObj], "llvm-nm");
      const renames = (nm.stdout || "").split(/\r?\n/).map((l) => /^\S+ T (\S+)$/.exec(l)).filter(Boolean).map((m) => m[1])
        .filter((n) => !/^bitmaps_/.test(n)).flatMap((n) => ["--redefine-sym", `${n}=difftest_glue_${n}`]);
      tool(join(CLANG, "llvm-objcopy.exe"), [...renames, glueObj], "llvm-objcopy");
    }
    for (const k of Object.keys(units)) unitObj[k + kind] = compile(units[k], join(out, `unit-${k}${kind}.o`), extra);
    built[kind] = true;
  }
  const unitObjs = Object.keys(units).map((k) => changed[k] ? compile(changed[k], join(out, `unit-${k}${tag}.o`), extra) : unitObj[k + kind]);
  const objs = [...unitObjs, glueObj, testObj, ...jpegObjs];
  const exe = join(out, `bitmaps-difftest${tag}.exe`);
  const link = (more, what) => tool(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, ...more, lib], what);
  const so = join(out, `stubs${kind}.o`);
  if (!built[`stubs${kind}`]) {
    const l0 = link(["-Wl,--no-demangle", "-Wl,--error-limit=0"]);
    const stubs = [...new Set([...((l0.stdout || "") + (l0.stderr || "")).matchAll(/undefined symbol: (\S+)/g)].map((m) => m[1]))].sort();
    const fns = stubs.filter((s) => /^_Z|^jpeg_/.test(s)), data = stubs.filter((s) => !/^_Z|^jpeg_/.test(s));
    writeFileSync(join(out, `stubs${kind}.s`), "\t.text\n" + fns.map((s) => `\t.globl\t${s}\n${s}:\n\tretq\n`).join("") +
      "\t.bss\n" + data.map((s) => `\t.globl\t${s}\n\t.p2align\t4\n${s}:\n\t.zero\t65536\n`).join(""));
    tool(join(CLANG, "clang.exe"), ["--target=x86_64-w64-mingw32", "-c", join(out, `stubs${kind}.s`), "-o", so], "stubs");
    built[`stubs${kind}`] = stubs;
  }
  link([so], "link");
  return { exe, stubs: built[`stubs${kind}`] };
}

const game = opt("--game", process.env.SUMMONER_GAME);
const archives = game ? readdirSync(game).filter((f) => /\.vpp$/i.test(f)).sort().map((f) => join(game, f)) : [];
if (!archives.length) console.log("no archives (--game DIR or SUMMONER_GAME): made-up files only");

if (args.includes("--check")) {
  const { exe } = build({}, "-check", true);
  let bad = 0;
  for (const fault of [0, 1, 2]) {
    const r = spawnSync(exe, [opt("--cases", "60000"), opt("--seed", "1"), String(fault), ...(fault ? [] : archives)], { encoding: "latin1", maxBuffer: 1 << 28, cwd: out });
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
  const { exe, stubs } = build({}, "", false);
  console.log(`built ${exe} (${stubs.length} stubs${args.includes("--stubs") ? `: ${stubs.join(" ")}` : ""}); ${MUTANTS.length} mutants apply`);
  if (args.includes("--no-run")) process.exit(0);
  const r = spawnSync(exe, [opt("--cases", "200000"), opt("--seed", "1"), "-1", ...archives], { stdio: "inherit", cwd: out });
  process.exit(r.status ?? 1);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => m[1] === mut);
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[1]).join(", ")}`); process.exit(2); }
build({}, "", false);
const runMutant = (exe, f) => new Promise((done) => {
  const p = spawn(exe, [opt("--cases", "30000"), opt("--seed", "1"), String(f)], { cwd: out });
  let text = "";
  p.stdout.on("data", (d) => { text += d; });
  const timer = setTimeout(() => p.kill(), 120000);
  p.on("close", (code) => { clearTimeout(timer); done({ text, code }); });
});
let missed = 0, running = [];
for (const [mi, m] of list.entries()) {
  const file = join(out, `mutant-${m[1]}.cpp`);
  writeFileSync(file, mutate(readFileSync(units[m[0]], "utf8"), m));
  const { exe } = build({ [m[0]]: file }, `-mutant${mi % 3}-${m[0]}`, false);
  const { text, code } = await runMutant(exe, FUNCTIONS.indexOf(m[1]));
  const row = /^caught: (\S+) after (\d+) calls/m.exec(text);
  if (!row) missed++;
  console.log(`mutant ${m[1]}: ${row ? `a difference at its call ${row[2]} -> caught` : `no difference of it (exit ${code}) -> NOT CAUGHT`}`);
}
console.log(`${list.length - missed} of ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
