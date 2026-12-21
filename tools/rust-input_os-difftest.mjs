// The differential test of the Rust port's module input_os (round 7, 2026-12-16; src/rust/notes/input_os.md): the
// input, keyboard, mouse and os units against their Rust (src/rust/pathfinding/src/input_os.rs), out of the game, in
// the check build's arrangement: the units with RUST_INPUT_OS_CHECK, the glue modern/rust_input_os.cpp in check mode
// (C++ first, world calls recorded, the Rust replaying them) on a fake world (INPUT_OS_DIFFTEST: no real window, key,
// cursor or clock is touched), random calls of every public function. See src/rust/pathfinding/src/input_os/difftest.cpp.
//
//   node tools/rust-input_os-difftest.mjs [--cases N (60000)] [--seed S (1)] [--seeds K (4)] [--no-run] [--mutate NAME[,NAME...]|all]
//
// --mutate NAME: the negative control. input_os.rs is copied into the build folder with one deliberate change in the
// Rust function NAME (the table below; never in the source tree), and the row named in the table's last column must
// report differences. --mutate all runs every mutant in turn; exit code 0 only if every one was caught.
//
// The Rust module is compiled alone with rustc (src/rust/pathfinding/src/input_os/difftest_root.rs; no dependency).
// Needs CLANG_DIR (llvm-mingw) and rustc with the x86_64-pc-windows-gnullvm target. Output: build/input_os-difftest.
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
const out = join(repo, "build", "input_os-difftest");
mkdirSync(out, { recursive: true });
const src = join(repo, "src", "decomp");
const rsDir = join(repo, "src", "rust", "pathfinding", "src");

// One deliberate change per Rust function: [function, text in its body, replacement, the row that must see it].
const MUTANTS = [
  ["rs_input_os_cmd_slew", "rs_input_os_slew_set_enabled(0);", "rs_input_os_slew_set_enabled(1);", "cmd_slew"],
  ["slew_mode_on", "& 1 == 0", "& 2 == 0", "cmd_slew"],
  ["rs_input_os_input_drain_events", "input_os_c_mp_local_type_ge5()", "!input_os_c_mp_local_type_ge5()", "input_drain_events"],
  ["rs_input_os_input_drain_events", "input_os_c_ui_process(key, true)", "input_os_c_ui_process(key, false)", "input_drain_events"],
  ["rs_input_os_input_drain_events", "GF_SCRIPT_EDITOR) != 0 && EDITOR_INPUT != 0", "GF_SCRIPT_EDITOR) != 0", "input_drain_events"],
  ["rs_input_os_player_input_frame", "if input_os_c_interface_screen_is_fullscreen() {", "if !input_os_c_interface_screen_is_fullscreen() {", "player_input_frame"],
  ["rs_input_os_player_read_mouse_input", "*inp |= PI_GRAVE_SHIFT;", "*inp |= PI_GRAVE;", "player_read_mouse_input"],
  ["rs_input_os_camera_process_input", "zoom = (w(zoom) - 10.0) as f32;", "zoom = (w(zoom) - 11.0) as f32;", "camera_process_input"],
  ["rs_input_os_camera_key_yaw", "crate::glue::cvtt(w(l) - w(r))", "crate::glue::cvtt((l - r) as f64)", "camera_key_yaw"],
  ["rs_input_os_camera_key_zoom", "let d = rs_input_os_key_down_time(DIK_DOWN);", "let d = rs_input_os_key_down_time(DIK_UP);", "camera_key_zoom"],
  ["rs_input_os_camera_key_extra_axis", "    0\n}", "    (key_inited != 0) as c_int\n}", "camera_key_extra_axis"],
  ["rs_input_os_slew_set_enabled", "input_os_c_camera_set_follow_flags(false, true);", "input_os_c_camera_set_follow_flags(true, true);", "slew_set_enabled"],
  ["rs_input_os_key_mark", "keycode |= 0x800;", "keycode |= 0x400;", "key_mark"],
  ["rs_input_os_key_remap_layout", "0x27 => 0x32,", "0x27 => 0x33,", "key_remap_layout"],
  ["set_numlock", "state[VK_NUMLOCK] = on;", "state[VK_NUMLOCK + 1] = on;", "key_numlock_off"],
  ["rs_input_os_key_numlock_off", "set_numlock(0);", "set_numlock(2);", "key_numlock_off"],
  ["scancode_of", "scancode += 0x80;", "scancode += 0x81;", "key_on_keydown"],
  ["rs_input_os_key_on_keydown", "rs_input_os_key_mark(scancode_of(vk, lparam), 1, latency);", "rs_input_os_key_mark(scancode_of(vk, lparam), 1, latency + 1);", "key_on_keydown"],
  ["rs_input_os_key_on_keyup", "rs_input_os_key_mark(KEY_SYSRQ, 0, latency);", "rs_input_os_key_mark(KEY_SYSRQ, 1, latency);", "key_on_keyup"],
  ["rs_input_os_key_init", "key_repeat_enabled = 1;", "key_repeat_enabled = 0;", "key_init"],
  ["rs_input_os_key_close", "key_numlock_restore = 0;", "key_numlock_restore = 2;", "key_close"],
  ["rs_input_os_key_numlock_on", "set_numlock(1);", "set_numlock(0);", "key_numlock_on"],
  ["rs_input_os_key_msg_handler", "0x8 | 0x7 =>", "0x8 =>", "key_msg_handler"],
  ["rs_input_os_key_numlock_fix", "if info.platform_id == 2 {", "if info.platform_id == 1 {", "key_numlock_fix"],
  ["rs_input_os_key_numlock_is_on", "state[VK_NUMLOCK] != 0", "state[VK_NUMLOCK] > 1", "key_numlock_is_on"],
  ["rs_input_os_key_flush", "(*t).total[i] = 0;", "(*t).total[i] = 1;", "key_flush"],
  ["rs_input_os_key_down_time", "if elapsed <= 1 {", "if elapsed <= 2 {", "key_down_time"],
  ["rs_input_os_key_to_ascii", "if shifted != 0 {", "if shifted == 0 {", "key_to_ascii"],
  ["rs_input_os_key_inkey", "if (*t).queue_head as u32 >= 16 {", "if (*t).queue_head as u32 >= 15 {", "key_inkey"],
  ["rs_input_os_key_get_press_count", "(*t).press_counts[key as usize] = 0;", "(*t).press_counts[key as usize] = n;", "key_get_press_count"],
  ["rs_input_os_key_queue_not_empty", "result = 1;", "result = 2;", "key_queue_not_empty"],
  ["rs_input_os_key_is_down", "*down_state(key as isize) != 0", "*down_state((key ^ 1) as isize) != 0", "key_is_down"],
  ["rs_input_os_mouse_update", "mouse_dz = mouse_z.wrapping_sub(mouse_last_z);", "mouse_dz = mouse_last_z.wrapping_sub(mouse_z);", "mouse_update"],
  ["rs_input_os_mouse_set_pos", "input_os_w_SetCursorPos(pt.x, pt.y);", "input_os_w_SetCursorPos(pt.y, pt.x);", "mouse_set_pos"],
  ["rs_input_os_mouse_di_read", "mouse_x = mouse_screen_w.wrapping_sub(1);", "mouse_x = mouse_screen_w;", "mouse_di_read"],
  ["rs_input_os_mouse_init", "mouse_y = mouse_screen_h / 2;", "mouse_y = mouse_screen_h / 3;", "mouse_init"],
  ["rs_input_os_mouse_di_init", "mouse_di_active = 1;\n    0\n", "mouse_di_active = 1;\n    1\n", "mouse_di_init"],
  ["rs_input_os_mouse_msg_handler", "0x207 => input_os_c_mouse_button(2, true),", "0x207 => input_os_c_mouse_button(1, true),", "mouse_msg_handler"],
  ["rs_input_os_mouse_close", "mouse_inited = 0;", "mouse_inited = 2;", "mouse_close"],
  ["rs_input_os_mouse_di_close", "mouse_di_active = 0;", "mouse_di_active = 1;", "mouse_di_close"],
  ["rs_input_os_mouse_flush", "(*l).down = 0;", "(*l).down = 1;", "mouse_flush"],
  ["rs_input_os_mouse_mark_button", "(*l).double_clicked = 1;", "(*l).double_clicked = 2;", "mouse_mark_button"],
  ["rs_input_os_mouse_clear_clicks", "(*b).releases = 0;", "(*b).releases = 1;", "mouse_clear_clicks"],
  ["rs_input_os_mouse_get_pos", "*z = mouse_z;", "*z = mouse_wheel;", "mouse_get_pos"],
  ["rs_input_os_mouse_move_to", "if x != mouse_x || y != mouse_y {", "if x != mouse_x {", "mouse_move_to"],
  ["rs_input_os_mouse_is_down", "(*btn(button as isize)).down != 0", "(*btn_live(button as isize)).down != 0", "mouse_is_down"],
  ["rs_input_os_mouse_was_double_clicked", "(*btn(button as isize)).double_clicked != 0", "(*btn(button as isize)).double_clicked == 0", "mouse_was_double_clicked"],
  ["rs_input_os_mouse_time_since_press", "mouse_double_click_time.wrapping_sub(", "400i32.wrapping_sub(", "mouse_time_since_press"],
  ["rs_input_os_mouse_was_pressed", "(*btn(button as isize)).presses > 0", "(*btn(button as isize)).presses > 1", "mouse_was_pressed"],
  ["rs_input_os_mouse_was_released", "(*btn(button as isize)).releases > 0", "(*btn(button as isize)).releases >= 0", "mouse_was_released"],
  ["rs_input_os_mouse_get_delta", "*dz = mouse_dz;", "*dz = mouse_dy;", "mouse_get_delta"],
  ["rs_input_os_clamp_int", "        *v = hi;", "        *v = hi - 1;", "clamp_int"],
  ["rs_input_os_os_find_window_callback", "os_prev_instance_found = 1;", "os_prev_instance_found = 2;", "os_find_window_callback"],
  ["rs_input_os_timer_wait", "input_os_w_Sleep(ms as u32);", "input_os_w_Sleep(ms as u32 + 1);", "timer_wait"],
  ["rs_input_os_os_get_main_wnd", "    main_wnd\n}", "    os_instance_mutex\n}", "os_get_main_wnd"],
  ["rs_input_os_os_foreground", "is_main_wnd_active != 0", "is_main_wnd_active == 0", "os_foreground"],
  ["rs_input_os_os_add_msg_handler", "os_num_msg_handlers = i.wrapping_add(1);", "os_num_msg_handlers = i.wrapping_add(2);", "os_add_msg_handler"],
  ["rs_input_os_os_poll", "rs_input_os_os_pump_messages(0);", "", "os_poll"],
  ["rs_input_os_os_pump_messages", "input_os_w_TranslateMessage(&msg);", "", "os_pump_messages"],
  ["rs_input_os_os_init", "os_inited = 1;", "os_inited = 2;", "os_init"],
  ["rs_input_os_os_find_previous_instance", "title.s(b\"[run] - \")", "title.s(b\"[run]- \")", "os_find_previous_instance"],
  ["rs_input_os_os_init_window", "rs_input_os_os_create_window();", "", "os_init_window"],
  ["rs_input_os_os_create_window", "style: 0x1023,", "style: 0x1003,", "os_create_window"],
  ["rs_input_os_os_wndproc", "0x113 | 0x310 | 0x311 | 0x7e => 0,", "0x113 | 0x310 | 0x7e => 0,", "os_wndproc"],
  ["rs_input_os_os_atexit_nop", "count(C_OS_ATEXIT_NOP);", "count(C_OS_ATEXIT_NOP); mouse_x = 1;", "os_atexit_nop"],
  ["rs_input_os_os_close_main_window", "input_os_w_PostMessageA(main_wnd, 0x2, 0, 0);", "input_os_w_PostMessageA(main_wnd, 0x10, 0, 0);", "os_close_main_window"],
  ["rs_input_os_os_seed_random", "    input_os_w_rand();\n    input_os_w_rand();\n}", "    input_os_w_rand();\n}", "os_seed_random"],
  ["rs_input_os_cpu_read_tsc", "input_os_w_rdtsc() as u32", "(input_os_w_rdtsc() >> 1) as u32", "cpu_read_tsc"],
  ["rs_input_os_cpu_identify", "*mhz = rate.wrapping_mul(1666667) / 100000;", "*mhz = rate.wrapping_mul(1666667) / 100001;", "cpu_identify"],
  ["rs_input_os_PrintSystemInfo", "ram_val = ram_val.wrapping_shl(2);", "ram_val = ram_val.wrapping_shl(1);", "PrintSystemInfo"],
];

function mutate(text, [fn, from, to]) {
  const t = text.replace(/\r\n/g, "\n");
  const def = new RegExp(`^(pub )?(unsafe )?(extern "C" )?fn ${fn}\\b`, "m").exec(t);
  if (!def) throw new Error(`mutant ${fn}: definition not found`);
  const at = t.indexOf(from, def.index);
  if (at < 0) throw new Error(`mutant ${fn}: "${from}" not found after the definition`);
  const end = t.indexOf("\n}\n", def.index);
  if (end >= 0 && at > end + 2) throw new Error(`mutant ${fn}: "${from}" is past the end of the function`);
  return t.slice(0, at) + to + t.slice(at + from.length);
}

process.env.CARGO_NET_OFFLINE = "true";
const cargo = findCargo();
if (!cargo) { console.error("cargo / rustc not found (rustup)"); process.exit(2); }
const rustc = cargo === "cargo" ? "rustc" : cargo.replace(/cargo(\.exe)?$/i, "rustc$1");
function buildRust(root, lib) {
  const rr = spawnSync(rustc, ["--edition", "2021", "--crate-type", "staticlib", "--crate-name", "input_os", "--target", RUST_TARGET,
    "-C", "opt-level=2", "-C", "panic=abort", "-C", "codegen-units=1", "-o", lib, root], { encoding: "latin1" });
  if (rr.status) { console.error(`rustc failed\n${rr.stdout}${rr.stderr}`); process.exit(1); }
  return lib;
}

// The 64-bit player build's flags and defines (tools/link-build.mjs), the module's check pair and the fake world.
const flags = ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", "-fno-strict-aliasing",
  "-fno-exceptions", "-fno-cxx-exceptions", "-fno-sized-deallocation", "-O2", "-std=c++14", "-w", "-D_MT", "-D_WIN32", "-DWIN32",
  ...["FIXED_BUILD", "EXPERIMENTAL_BUILD", "SHIPPED_NOCD", "REBUILT_OPENGL", "MODERN_BUILD", "RUST_INPUT_OS", "RUST_INPUT_OS_CHECK",
    "INPUT_OS_DIFFTEST"].map((d) => `-D${d}`),
  "-I", join(src, "include"), "-I", join(src, "include", "vsdk"), "-I", join(src, "game")];
const compile = (u, obj) => {
  const r = spawnSync(join(CLANG, "clang++.exe"), [...flags, "-c", u, "-o", obj], { encoding: "latin1" });
  if (r.status) { console.error(`compile failed: ${u}\n${r.stdout}${r.stderr}`); process.exit(1); }
  return obj;
};
const units = ["game/unnamed_input_0x4343a0.cpp", "vsdk/unnamed_key_0x5093a0.cpp", "vsdk/unnamed_mouse_0x500a30.cpp",
  "vsdk/unnamed_os_0x530b90.cpp", "modern/rust_input_os.cpp"];
const objs = units.map((u, i) => compile(join(src, u), join(out, `u${i}.o`)));
objs.push(compile(join(rsDir, "input_os", "difftest.cpp"), join(out, "difftest.o")));

function link(lib, tag) {
  const exe = join(out, `input_os-difftest${tag}.exe`);
  const l = spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-static", "-o", exe, ...objs, lib,
    "-ldinput", "-ldxguid", "-lole32", "-luser32", "-lwinmm", "-lgdi32"], { encoding: "latin1" });
  if (l.status) { console.error(`link failed\n${l.stdout}${l.stderr}`); process.exit(1); }
  return exe;
}

function runAll(exe, cases, seeds) {
  const rows = new Map();
  let firstDiffs = "";
  for (let s = 1; s <= seeds; s++) {
    const r = spawnSync(exe, [String(cases), String(Number(opt("--seed", "1")) * 1000 + s)], { encoding: "latin1", maxBuffer: 1 << 26 });
    const o = (r.stdout || "") + (r.stderr || "");
    if (!/input_os difftest:/.test(o)) { console.error(`seed ${s}: no result (exit ${r.status})\n${o.slice(-3000)}`); process.exit(1); }
    for (const m of o.matchAll(/^\s+(\S+)\s+(\d+) calls (\d+) differences/gm)) {
      const p = rows.get(m[1]) || [0, 0];
      rows.set(m[1], [p[0] + Number(m[2]), p[1] + Number(m[3])]);
    }
    if (/differs/.test(o) && firstDiffs.length < 6000) firstDiffs += `seed ${s}:\n` + o.split("\n").filter((l) => /differs/.test(l)).slice(0, 8).join("\n") + "\n";
  }
  return { rows, firstDiffs };
}

const lib = buildRust(join(rsDir, "input_os", "difftest_root.rs"), join(out, "libinput_os.a"));
const mut = opt("--mutate");
if (!mut) {
  const exe = link(lib, "");
  console.log(`built ${exe}`);
  if (args.includes("--no-run")) process.exit(0);
  const t0 = Date.now(), cases = Number(opt("--cases", "60000")), seeds = Number(opt("--seeds", "4"));
  const { rows, firstDiffs } = runAll(exe, cases, seeds);
  let total = 0, zero = [];
  for (const [name, [n, d]] of rows) { console.log(`  ${name.padEnd(26)} ${n} calls ${d} differences`); total += d; if (!n) zero.push(name); }
  if (firstDiffs) console.log(firstDiffs);
  if (zero.length) console.log(`not called: ${zero.join(", ")}`);
  console.log(`input_os difftest: ${seeds} seeds x ${cases} cases: ${total} differences (${((Date.now() - t0) / 1000).toFixed(1)} s)`);
  process.exit(total || zero.length ? 1 : 0);
}

const list = mut === "all" ? MUTANTS : MUTANTS.filter((m) => mut.split(",").includes(m[0]));
if (!list.length) { console.error(`no mutant for ${mut}; known: ${MUTANTS.map((m) => m[0]).join(", ")}`); process.exit(2); }
const text = readFileSync(join(rsDir, "input_os.rs"), "utf8");
const glueRs = join(rsDir, "glue.rs").replace(/\\/g, "/");
let missed = 0;
for (const m of list) {
  const file = join(out, "mutant_input_os.rs");
  writeFileSync(file, mutate(text, m));
  const root = join(out, "mutant_root.rs");
  writeFileSync(root, readFileSync(join(rsDir, "input_os", "difftest_root.rs"), "utf8")
    .replace('#[path = "../glue.rs"]', `#[path = "${glueRs}"]`).replace('#[path = "../input_os.rs"]', `#[path = "${file.replace(/\\/g, "/")}"]`));
  const exe = link(buildRust(root, join(out, "libinput_os-mutant.a")), "-mutant");
  const { rows } = runAll(exe, mut === "all" ? 20000 : 60000, 2);   // two seeds: agent mode on and off
  const row = rows.get(m[3]);
  const caught = row && row[1] > 0;
  if (!caught) missed++;
  console.log(`mutant ${m[0]}: ${row ? `${row[1]} differences in ${row[0]} ${m[3]} calls` : "no row"} -> ${caught ? "caught" : "NOT CAUGHT"}`);
}
console.log(`${list.length - missed} of ${list.length} mutants caught`);
process.exit(missed ? 1 : 0);
