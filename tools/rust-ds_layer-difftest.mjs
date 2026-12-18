// The differential test of the Rust port's module ds_layer (round 9, 2026-12-17; src/rust/notes/ds_layer.md): the
// units vsdk/unnamed_ds_0x55bf90.cpp and vsdk/unnamed_ds3d_0x55ddb0.cpp against their Rust
// (src/rust/pathfinding/src/ds_layer.rs), out of the game, in the check build's arrangement: the glue
// modern/rust_ds_layer.cpp in check mode runs the C++ first (the device recorded by helper_sound's shims, the calls out
// of the module by the glue) and replays both to the Rust, then compares; so this test is the check mode itself,
// driven by random calls over a fake device with failures (src/rust/pathfinding/src/ds_layer/difftest.cpp). No game
// files, no sound device.
//
//   node tools/rust-ds_layer-difftest.mjs [--cases N (4000)] [--seed S (1)] [--runs R (12)] [--no-run] [--mutate NAME|all]
//
// --mutate NAME[,NAME...] / A-B (a slice of the table) / all: the negative control. ds_layer.rs is copied into the build folder with one deliberate change in the
// Rust function NAME (the table below; never in the source tree), and the row named in the table's last column must
// report differences (or, after a |, the public caller whose comparison runs the function: a function the game
// reaches only inside another compared call). --mutate all runs every mutant in turn; exit code 0 only if every one was caught.
//
// Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output: build/ds_layer-difftest.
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
const out = join(repo, "build", "ds_layer-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const rsDir = join(repo, "src", "rust", "pathfinding", "src");

// One deliberate change per Rust function: [function, text in its body, replacement, the row that must see it].
const MUTANTS = [
  ["rs_ds_layer_ds_is_3d_buffer", "caps.flags & DSBCAPS_CTRL3D != 0", "caps.flags & DSBCAPS_CTRLPAN != 0", "ds_is_3d_buffer"],
  ["rs_ds_layer_ds_duplicate_buffer", "(*c).pds3db = null_mut();\n        return -1;", "(*c).pds3db = null_mut();\n        return -2;", "ds_duplicate_buffer"],
  ["rs_ds_layer_ds_eax_init", "desc.buffer_bytes = 32;", "desc.buffer_bytes = 33;", "ds_eax_init"],
  ["rs_ds_layer_ds_init", "ds_eax_enabled = 0;\n            created", "created", "ds_init"],
  ["rs_ds_layer_ds_init_buffers", "(*b).ref_count = 0;", "(*b).ref_count = 1;", "ds_init_buffers"],
  ["rs_ds_layer_ds_init_channels", "for i in 0..DS_MAX_CHANNELS {", "for i in 1..DS_MAX_CHANNELS {", "ds_init_channels"],
  ["rs_ds_layer_ds_channel_init", "(*c).stream = -1;", "(*c).stream = 0;", "ds_channel_init"],
  ["rs_ds_layer_ds_init_volume_table", "* 1000.0);", "* 1000.5);", "ds_init_volume_table"],
  ["rs_ds_layer_ds_close", "ds_layer_w_acm_close();", "", "ds_close"],
  ["rs_ds_layer_ds_close_channels", "for i in 0..DS_MAX_CHANNELS {", "for i in 1..DS_MAX_CHANNELS {", "ds_close_channels"],
  ["rs_ds_layer_ds_channel_release", "if (*c).flags & DS_CHANNEL_FADING != 0 {", "if (*c).flags & DS_CHANNEL_PAUSED != 0 {", "ds_channel_release"],
  ["rs_ds_layer_ds_close_buffers", "for i in 0..DS_MAX_BUFFERS {", "for i in 1..DS_MAX_BUFFERS {", "ds_close_buffers"],
  ["rs_ds_layer_ds_sound_release", "(*b).hash = -1;", "(*b).hash = 0;", "ds_sound_release"],
  ["rs_ds_layer_ds_load_buffer", "(*b).group = group;", "(*b).group = group + 1;", "ds_load_buffer"],
  ["rs_ds_layer_ds_load_buffer_data", "if streamed {\n        return 0;", "if streamed {\n        return 1;", "ds_load_buffer_data"],
  ["rs_ds_layer_ds_create_buffer", "desc.buffer_bytes = (*b).data_ck.cksize;", "desc.buffer_bytes = (*b).data_ck.cksize + 1;", "ds_create_buffer"],
  ["rs_ds_layer_ds_fill_buffer", "ds_shim_release(b);\n    -1", "-1", "ds_fill_buffer"],
  ["rs_ds_layer_ds_get_3d_interface", "*out = null_mut();\n    -1", "-1", "ds_get_3d_interface"],
  ["rs_ds_layer_ds_load_buffer_acm", "ds_layer_w_acm_stream_open((*b).format, &mut pcm, &mut stream, 16)", "ds_layer_w_acm_stream_open((*b).format, &mut pcm, &mut stream, 8)", "ds_load_buffer_acm"],
  ["rs_ds_layer_ds_wav_open", "if buffer < 0 {\n        return -1;", "if buffer < 1 {\n        return -1;", "ds_wav_open"],
  ["rs_ds_layer_ds_find_free_buffer", "(*p as i32 as u32)", "(*p as u8 as u32)", "ds_find_free_buffer"],
  ["rs_ds_layer_ds_find_buffer", "if free_index == -1 && (*b).hash == -1 {", "if (*b).hash == -1 {", "ds_find_buffer"],
  ["rs_ds_layer_ds_unload_buffer", "if (*b).ref_count == 0 {", "if (*b).ref_count <= 1 {", "ds_unload_buffer"],
  ["rs_ds_layer_ds_play_3d", "ds_shim_ds3db_set_mode((*c).pds3db, DS3DMODE_NORMAL, DS3D_IMMEDIATE);", "ds_shim_ds3db_set_mode((*c).pds3db, DS3DMODE_DISABLE, DS3D_IMMEDIATE);", "ds_play_3d"],
  ["rs_ds_layer_ds_volume_to_attenuation", "if v > 100 {\n        v = 100;", "if v > 99 {\n        v = 99;", "ds_volume_to_attenuation"],
  ["rs_ds_layer_ds_find_free_channel", "free_channel = i;\n                rs_ds_layer_ds_channel_release(i);", "free_channel = i;", "ds_find_free_channel"],
  ["rs_ds_layer_ds_play", "if looping as u8 == 1 {", "if looping != 0 {", "ds_play"],
  ["rs_ds_layer_ds_play_streamed", "(*c).flags |= DS_CHANNEL_STREAMED;", "(*c).flags |= DS_CHANNEL_LOOPING;", "ds_play_streamed"],
  ["rs_ds_layer_ds_stream_open", "desc.flags = DSBCAPS_CTRLVOLUME | DSBCAPS_CTRLPAN | DSBCAPS_LOCSOFTWARE;", "desc.flags = DSBCAPS_CTRLVOLUME | DSBCAPS_CTRLPAN;", "ds_stream_open"],
  ["rs_ds_layer_ds_stream_read_chunk", "if src_used < got {", "if src_used <= got {", "ds_stream_read_chunk"],
  ["rs_ds_layer_ds_stop", "if ch >= 0 {", "if ch > 0 {", "ds_stop"],
  ["rs_ds_layer_ds_stop_fade", "if ms < 75 {", "if ms < 74 {", "ds_stop_fade"],
  ["rs_ds_layer_ds_do_frame", "for i in 0..DS_MAX_CHANNELS {", "for i in 1..DS_MAX_CHANNELS {", "ds_do_frame"],
  ["rs_ds_layer_ds_channel_update_fade", "if v <= 0.0 {", "if v < 0.0 {", "ds_channel_update_fade|ds_do_frame"],
  ["rs_ds_layer_ds_channel_is_playing", "(status & DSBSTATUS_PLAYING) as i32", "(status & 5) as i32", "ds_channel_is_playing"],
  ["rs_ds_layer_ds_pause_all", "if all as u8 != 0 ||", "if all != 0 ||", "ds_pause_all"],
  ["rs_ds_layer_ds_channel_unpause", "(*c).flags &= !DS_CHANNEL_PAUSED;", "", "ds_channel_unpause"],
  ["rs_ds_layer_ds_unpause_all", "for i in 0..DS_MAX_CHANNELS {", "for i in 1..DS_MAX_CHANNELS {", "ds_unpause_all"],
  ["rs_ds_layer_ds_stop_all", "for i in 0..DS_MAX_CHANNELS {", "for i in 1..DS_MAX_CHANNELS {", "ds_stop_all"],
  ["rs_ds_layer_ds_set_volume", "(*chan(ch)).volume = volume;", "", "ds_set_volume"],
  ["rs_ds_layer_ds_set_pan", "cvtt(w(pan) * 1000.0)", "cvtt(w(pan) * 1000.0) + 1", "ds_set_pan"],
  ["rs_ds_layer_ds_set_frequency", "ds_shim_dsb_set_frequency((*c).pdsb, freq);", "ds_shim_dsb_set_frequency((*c).pdsb, freq + 1);", "ds_set_frequency"],
  ["rs_ds_layer_ds_is_playing", "if ch < 0 {\n        return false;", "if ch < 0 {\n        return true;", "ds_is_playing"],
  ["rs_ds_layer_ds_get_format", "*channels = (*f).channels as i32;", "*channels = (*f).bits_per_sample as i32;", "ds_get_format"],
  ["rs_ds_layer_ds_get_frequency", "if ch < 0 {\n        return -1;", "if ch < 0 {\n        return 0;", "ds_get_frequency"],
  ["rs_ds_layer_ds_get_channel", "if sig < 0 {", "if sig < 1 {", "ds_get_channel"],
  ["rs_ds_layer_ds_get_num_playing_channels", "n += 1;", "n += 2;", "ds_get_num_playing_channels"],
  ["rs_ds_layer_ds_get_primary_buffer", "ds_primary_buffer\n", "ds_direct_sound\n", "ds_get_primary_buffer"],
  ["rs_ds_layer_ds_get_eax_property_set", "ds_eax_property_set\n", "ds_eax_buffer\n", "ds_get_eax_property_set"],
  ["rs_ds_layer_ds_error_string", "0x80070057 | 0x80040110 => b\"DSERR_NOAGGREGATION\\0\",", "0x80070057 => b\"DSERR_INVALIDPARAM\\0\",\n        0x80040110 => b\"DSERR_NOAGGREGATION\\0\",", "ds_error_string"],
  ["rs_ds_layer_ds_is_ds3d_enabled", "ds3d_enabled != 0", "ds_eax_enabled != 0", "ds_is_ds3d_enabled"],
  ["rs_ds_layer_ds_is_eax_enabled", "ds_eax_enabled != 0", "ds3d_enabled != 0", "ds_is_eax_enabled"],
  ["rs_ds_layer_ds_disable_eax", "ds_eax_enabled = 0;", "ds3d_enabled = 0;", "ds_disable_eax"],
  ["rs_ds_layer_ds_set_group_volume", "if volume < 0.0 {", "if volume < -0.5 {", "ds_set_group_volume"],
  ["rs_ds_layer_ds_estimate_duration", "(*b).riff_ck.cksize as f64 /", "(*b).riff_ck.cksize as f32 as f64 /", "ds_estimate_duration"],
  ["rs_ds_layer_ds_set_eax_environment", "if ds_eax_enabled != 0 {", "if ds_eax_enabled == 0 {", "ds_set_eax_environment"],
  ["rs_ds_layer_ds3d_update_buffer", "ds_shim_ds3db_set_min_distance(b, min_range, DS3D_DEFERRED);", "ds_shim_ds3db_set_min_distance(b, max_range, DS3D_DEFERRED);", "ds3d_update_buffer"],
  ["rs_ds_layer_ds3d_update_listener", "ds_shim_ds3dl_set_rolloff_factor(l, 2.0, DS3D_DEFERRED);", "ds_shim_ds3dl_set_rolloff_factor(l, 1.0, DS3D_DEFERRED);", "ds3d_update_listener"],
  ["rs_ds_layer_ds3d_close", "ds3d_initialized = 0;", "", "ds3d_close|ds_close"],
  ["rs_ds_layer_ds3d_release_listener", "ds3d_listener = null_mut();", "", "ds3d_release_listener"],
  ["rs_ds_layer_ds3d_init", "if (support & KSPROPERTY_SUPPORT_SET) | KSPROPERTY_SUPPORT_GET != 3 {", "if support != 3 {", "ds3d_init|ds_init"],
  ["rs_ds_layer_ds3d_init_listener", "ds3d_listener = null_mut();\n            return -1;", "ds3d_listener = null_mut();\n            return 0;", "ds3d_init_listener"],
];

function mutate(text, [fn, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const def = new RegExp(`^(pub )?(unsafe )?(extern "C" )?fn ${fn}\\b`, "m").exec(t);
  if (!def) throw new Error(`mutant ${fn}: definition not found`);
  const at = t.indexOf(from, def.index);
  if (at < 0) throw new Error(`mutant ${fn}: "${from}" not found after the definition`);
  const end = t.indexOf("\n}\n", def.index);
  if (end >= 0 && at > end) throw new Error(`mutant ${fn}: "${from}" is past the end of the function`);
  return t.slice(0, at) + to + t.slice(at + from.length);
}

const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
function buildRust(root, lib) {
  const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "ds_layer", "--target", RUST_TARGET,
    "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib, root], { encoding: "latin1" });
  if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }
  return lib;
}

// The 64-bit player build's flags and defines (tools/link-build.mjs), plus the module's check pair.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_DS_LAYER", "RUST_DS_LAYER_CHECK", "DS_LAYER_DIFFTEST"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj, extra = []) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, ...extra, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
// --shims DIR: helper_sound's shims from DIR (DIR/ds_shims.cpp, DIR/modern/ds_shims.h) instead of the tree, with the ds
// unit's renames forced (for a branch without the shims merged yet; development only).
const shimsDir = opt("--shims");
if (shimsDir) flags.push("-I", shimsDir);
const units = ["vsdk/unnamed_ds_0x55bf90.cpp", "vsdk/unnamed_ds3d_0x55ddb0.cpp", "modern/rust_ds_layer.cpp"];
const objs = units.map((u) => compile(join(src, u), join(out, u.replace(/.*\//, "").replace(".cpp", ".o")),
  shimsDir && u.includes("unnamed_ds_") ? ["-DDS_SHIM_UNIT", "-include", "modern/ds_shims.h"] : []));
objs.push(compile(shimsDir ? join(shimsDir, "ds_shims.cpp") : join(src, "modern", "ds_shims.cpp"), join(out, "ds_shims.o")));
objs.push(compile(join(rsDir, "ds_layer", "difftest.cpp"), join(out, "difftest.o")));

function link(lib, tag) {
  const exe = join(out, `ds_layer-difftest${tag}.exe`);
  const l = spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, lib, "-ldxguid",
    "-lwinmm", "-lmsacm32"], { encoding: "latin1" });
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
  return exe;
}

// Runs R seeds; returns the rows of the check's at-exit report summed.
function runAll(exe, cases, runs, tolerant = false) {
  const rows = new Map();
  let firstDiffs = "", info = "", crashed = 0;
  const seed = Number(opt("--seed", "1"));
  for (let r = 0; r < runs; r++) {
    const p = spawnSync(exe, [String(cases), String(seed * 1000 + r)], { encoding: "latin1", maxBuffer: 1 << 27, timeout: 600000 });
    const o = (p.stdout || "") + (p.stderr || "");
    if (!/at exit: per function/.test(o)) {
      // A mutant may crash the Rust side (the C++ runs first, so the C++ state never carries the mutant's error);
      // the unmutated driver never crashes (src/rust/notes/ds_layer.md).
      if (tolerant) { crashed++; continue; }
      console.error(`run ${r}: no result (exit ${p.status})\n${o.slice(-3000)}`);
      process.exit(1);
    }
    if (!info) info = o.split("\n").filter((l) => /ds_layer difftest:|at exit: \d+ differences|events:/.test(l)).join("\n");
    if (p.status) firstDiffs += `run ${r}: exit ${p.status}\n`;
    for (const line of o.split("\n")) {
      if (!/rust ds_layer: at exit: per function/.test(line)) continue;
      for (const m of line.matchAll(/ (\S+)\([ct]\) (\d+)\/(\d+)\/(\d+)/g)) {
        const q = rows.get(m[1]) || [0, 0, 0];
        rows.set(m[1], [q[0] + Number(m[2]), q[1] + Number(m[3]), q[2] + Number(m[4])]);
      }
    }
    if (/differs/.test(o) && firstDiffs.length < 4000) firstDiffs += o.split("\n").filter((l) => /differs/.test(l)).slice(0, 4).join("\n") + "\n";
  }
  return { rows, firstDiffs, info, crashed };
}

const lib = buildRust(join(rsDir, "ds_layer", "difftest_root.rs"), join(out, "libds_layer.a"));
const mut = opt("--mutate");
const cases = Number(opt("--cases", "4000")), runs = Number(opt("--runs", "12"));
if (!mut) {
  const exe = link(lib, "");
  console.log(`built ${exe}`);
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now();
  const { rows, firstDiffs, info } = runAll(exe, cases, runs);
  let total = 0, notCalled = [];
  for (const [name, [rs, cpp, d]] of rows) {
    console.log(`  ${name.padEnd(30)} ${String(rs).padStart(8)} Rust calls ${String(cpp).padStart(8)} C++ calls ${d} differences`);
    total += d;
    if (!rs) notCalled.push(name);
  }
  if (firstDiffs) console.log(firstDiffs);
  if (notCalled.length) console.log(`not called on the Rust side: ${notCalled.join(", ")}`);
  console.log(info.split("\n").slice(0, 4).join("\n"));
  console.log(`ds_layer difftest (the check mode): ${runs} runs x ${cases} cases: ${total} differences (${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(total || notCalled.length ? 1 : 0);
}

const list = mut === "all" ? MUTANTS : /^\d+-\d+$/.test(mut) ? MUTANTS.slice(...mut.split("-").map(Number))
  : MUTANTS.filter((m) => mut.split(",").includes(m[0]));
if (!list.length) { console.error(`no mutant for ${mut}; known: ${[...new Set(MUTANTS.map((m) => m[0]))].join(", ")}`); process.exit(2); }
const text = readFileSync(join(rsDir, "ds_layer.rs"), "utf8");
const glueRs = join(rsDir, "glue.rs").replace(/\\/g, "/");
let missed = 0;
for (const m of list) {
  const file = join(out, "mutant_ds_layer.rs");
  writeFileSync(file, mutate(text, m));
  const root = join(out, "mutant_root.rs");
  writeFileSync(root, readFileSync(join(rsDir, "ds_layer", "difftest_root.rs"), "utf8")
    .replace('#[path = "../glue.rs"]', `#[path = "${glueRs}"]`).replace('#[path = "../ds_layer.rs"]', `#[path = "${file.replace(/\\/g, "/")}"]`));
  const exe = link(buildRust(root, join(out, "libds_layer-mutant.a")), "-mutant");
  const { rows, crashed } = runAll(exe, cases, Math.min(runs, 6), true);
  // the row(s) that must see it: the function itself, or (after a |) the public caller whose comparison contains it
  const rowsOf = m[3].split("|").map((n) => rows.get(n)).filter(Boolean);
  const row = rowsOf.find((r) => r[2] > 0) || rowsOf[0];
  const caught = (row && row[2] > 0) || crashed > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]} (${m[1].replace(/\n/g, "\\n").slice(0, 50)}): ${row ? `${row[2]} differences in ${row[0]} ${m[3]} calls` : "no row"}${crashed ? `, ${crashed} runs crashed` : ""} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
console.log(`${list.length - missed} of ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
