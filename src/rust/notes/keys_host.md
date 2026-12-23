# keys_host: the keys host in Rust (round 14 stage 2, 2026-12-22)

Plan: [round14-plan.md](round14-plan.md), "Stage 2", lane keys. The C names: [host-cnames.md](host-cnames.md).

## What moved

| C++ (kept whole as the reference) | Rust | What |
|---|---|---|
| `modern/keys.cpp` | `src/rust/pathfinding/src/host_keys.rs` | `[KeyBindings]` (the double-buffered set, the physical-key table, the mouse buttons), `[ConsoleKeys]`, the `[Game]` hotkeys (ConfigKey, SpeedKey, SpeedFactor, SpeedMode, SpeedBadge) and `[Debug] ScriptEditorKey`, the window-message handler, the hotkey thread (`poll_hotkeys`) and the ini watcher thread (`watch_ini`) |
| `summonerfix/keynames.h` (KeyParse, KeyNameOf, Bindings, KeyParseSection) and controller.cpp's copy `pad_key_parse` | `host_keys/keynames.rs` | the key names and the parser; pure (no `extern`) |
| `experimental/controller.cpp` | `host_keys/controller.rs` | `[Controller]`: XInput loaded at run time, the pad mapping, the cursor, agent mode's synthetic pad |
| (Win32, the CRT, the glue) | `host_keys/sys.rs` | hand-declared Win32 (so the difftest needs no crate), the glue's `host_keys_c_*`, the log macros |

The glue `src/decomp/modern/rust_host_keys.cpp` (only under `RUST_HOST_KEYS` / `RUST_HOST_KEYS_RETIRED`) defines the public names
(`modern_keys_init`, `modern_key_bind`, `modern_key_physical`, `modern_mouse_button`, `modern_key_mark_raw`, `modern_keys_agent_speed`,
`modern_keys_speed_active`, `modern_keys_speed_badge`; `exp_controller_init`, `exp_controller_frame`, and the two exports
`ExpControllerSetSynthetic`, `ExpControllerSyntheticDone`) and picks the side with `[Debug] RustHost` (`modern_rust_host()`): 1 the
Rust (`rs_host_keys_*`), 0 the C++, which `keys.cpp` and `controller.cpp` then define as `cpp_*` (a `#define` per name at the top of
each file, under `RUST_HOST_KEYS`). These are C++ (mangled) names, so the public definitions are in the glue, not `#[no_mangle]` Rust:
host-cnames.md's rule 1 is for the shims' `extern "C"` names. Calls inside each C++ file stay on the C++ side. Under
`RUST_HOST_KEYS_RETIRED` (`link-build --retire host_keys`) both files compile to nothing and the glue calls the Rust alone (the Rust
calls no `cpp_*`). The glue also gives the Rust its calls into the C++ side: the host's ini, log and HostTrace (`host.cpp`,
`host_trace.cpp`, still C++: the display lane's), `exp_log` / `exp_ini_*` (the features lane's), `key_mark`, `mouse_mark_button`,
`mouse_set_pos`, `os_*`, `execute_command_line`, the cheat keys, and one table of the globals' addresses (`gameseq_state_cur`,
`game_flags`, `frametime_divisor`, `key_layout`, the mouse values), whoever defines them.

Both hosts log the same lines: the Rust formats with the glue's `_vsnprintf` (the formatter of `modern_log` and `exp_log`) and logs
with `"%s"`, so the float in `hotkeys: ... speed x%.1f` and the `%lu` are printed by the same C runtime.

## Threads (the plan's "Risks")

The C++ shares values between the game thread and its two threads through `volatile`. In the Rust every such value is an atomic:
the binding and console-key set pointers (`AtomicPtr`, release on the swap, acquire on the read; the set being filled is the one not
in use, as in the C++), `keys_on`, `key_injecting`, the physical-key table (256 `AtomicU8`), the hotkey settings (the speed factor as
f32 bits), `speed_on`, `agent_speed_req`. The hotkey thread stores the game's `frametime_divisor` through `AtomicU32::from_ptr` of its
address. The race the C++ has stays: a reader that took the set pointer before a swap reads the old set while the watcher may, two
reloads later, refill it (Inferred: harmless, as in the C++). The controller runs on the game thread only, except the synthetic state,
which keeps the C++'s spin lock (`swap` = `InterlockedExchange`) and its two interlocked flags. Nothing on the two threads allocates;
every index is masked to its table, so no bounds check can panic (with `panic = "abort"` a panic would end the game). No `&mut` to a
host static lives across a Win32 call (raw pointers to the statics). The thread procedures are `extern "system"`; the message handler
is `extern "C"` (the C++ `os_msg_handler`).

## Planted faults: `[Debug] RustKeysFault=1..3` (test only, Rust host only)

1. every bound game key of `[KeyBindings]` one higher (the forwarding of a binding: S=Down gives PageDown);
2. each `[ConsoleKeys]` command stored for the key one scan code higher (the command runs on the wrong key);
3. `[Game] SpeedFactor` one higher (the badge says "FAST x5" for 4; the `hotkeys:` log line).

Read once (the first init); a log line names it.

## The difftest: `tools/rust-host_keys-difftest.mjs`

The driver `host_keys/difftest.cpp` `#include`s `keys.cpp` and `controller.cpp` (so their static functions can be called; without
`RUST_HOST_KEYS`, so they keep their own names) with the clock, the loader, the ini section reader and `CreateThread` redirected to
stand-ins by `#define`; the Rust (`host_keys/difftest_root.rs`, rustc alone, `--cfg host_keys_difftest`) takes the same stand-ins
through its link names (`sys.rs`). One scenario per seed; both sides run the same steps from the same seed and record every call out
and a state dump (the binding set's and the console commands' hashes, the hotkey settings) after each reload. Then the pure parsers on
random strings and sections (`KeyParse` and `pad_key_parse` against the Rust; `KeyNameOf` on -5..0x111; `KeyParseSection`'s bytes and
count). Mutants (the difftest's only, never in the game's library): 1 case-sensitive names, 2 a 32-byte name accepted, 3 0x100 accepted,
4 Mouse4 as a target, 5 `#` lines parsed, 6 the physical key not recorded, 7 console commands cut to 94, 8 auto-repeat presses a bound
mouse button, 9 SpeedFactor up to 9, 10 no camera hysteresis, 11 trigger `>=`, 12 modifiers pressed last, 13 the stick's y not inverted.

**Observed 2026-12-22 (22:29):** 300 seeds equal (457,654 events, 128,359 log lines); each of the 13 mutants and the 3 faults caught
(mutant 6 at seed 3, 8 at seed 7, 11 at seed 21, 2 at seed 22, the others at seed 1 or 2).

What it does not cover (Inferred): the two threads' loops themselves (`poll_hotkeys`, `watch_ini`: real `GetAsyncKeyState`, the
foreground window, the change notification) and `open_config_app`; the game's runs cover the watcher (the log is in the watched folder,
so it reloads all the time) and the speed key (agent mode's `speedkey`).

## The game's witness (asked of game2, 2026-12-22)

`RustHost=0` against 1 in one `--rust` exe, and settled against `--rust`: the state trace, the screen trace, PixTrace and captures, the
host log's key lines, experimental.log's `controller:` lines. Scenarios: four new ones (`tools/repro/keys-*.txt`: bindings with mouse
buttons and side buttons through `postmsg`, the editor key and console keys, the speed badge, `[Controller] Enabled=1`), and existing
ones that use the test folders' `[KeyBindings]` (S=Down, Tab=S) and `[ConsoleKeys]`. The agent's `pad` command is refused in frame mode
(the synthetic pad is timed by the wall clock), so the pad mapping's witness is the difftest; in the game the controller's init, the
XInput loading and the frame path with no pad connected run.

Results: see "Acceptance" below.

**A finding of the C++ (Observed 2026-12-22, keys-editor-console, both hosts alike):** an ignored `[ConsoleKeys]` line (there:
`Numpad9=`, an empty command) is logged at every reload, `load_console_keys`'s "only on a change" rule covers its count line only. The
log is in the watched folder, so each such line starts the next reload: the watcher rereads the sections about every 150 ms for the
whole run (72 "ignored" lines in a 1,200-frame run). Kept as it is (the reference's behaviour); harmless except for the log's size
(Inferred). Not in game-bugs.md: it is our host's, not the game's.

## Acceptance

**Builds (Observed 2026-12-22, on 2b22abd9 = e2e56b0c + helper 98ab1ea8, 9e96e175 + this lane):** x64 `--rust`, `--rust-check`
and `--retire host_keys`: `unresolved 0; multiply defined 0`; the retired exe keeps 0 bytes of `keys.cpp` and `controller.cpp`
("retired host_keys: .text kept modern/keys.cpp 0, experimental/controller.cpp 0, modern/rust_host_keys.cpp 664 bytes"). VC6
`--config experimental` and 32-bit clang `--config experimental --compiler clang`: `unresolved 0; multiply defined 0` (the two C++ files
changed only under the new defines; no shared header changed, so the sweep's bytes cannot move: Inferred, the sweep not run).
`llvm-nm`: `modern_keys.obj` defines `cpp_modern_key_bind` ... and no public name, `modern_rust_host_keys.obj` the public names and
the two exports.

**The game (game2, 2026-12-22 23:49 to 2026-12-23 00:15; `R14/game2/results/keys-SUMMARY.txt`; Observed):** the `--rust` exe of
2b22abd9, settled = main e2e56b0c's. 14 scenarios (the four `keys-*` and ten that use the test folders' `[KeyBindings]` or
`[ConsoleKeys]`), kinds settled, `RustHost=0`, `RustHost=1`: **42 of 42 comparisons identical** on every instrument the judge reads
(state, PixTrace, the screen trace, GlTrace, GrTrace, the file, sound and table traces, the globals image, the start-up lists,
captures). HostTrace: identical, or identical without the focus lines that parallel runs change (game2's filter). The log compares:
experimental.log's `controller:` lines identical (the grep also caught the `rust conversation` counter lines, which follow the wall
clock); summonerfix.log's key lines identical except the number of "console keys: ignored" lines (64 against 69: the watcher's
feedback above, timed by the wall clock). In the runs: Mouse4 cycled the party, V opened the automap (screen 3), R the inventory
(screen 1), the editor key logged on and off, both console keys ran, fast mode logged on and off. Unknown: whether Q's left click
reached a walkable point (the party did not move, in both hosts).

**Planted faults (game2, against `RustHost=0`):** 1 caught on keys-bindings-mouse (state from frame 801, V gives N instead of M) and
keys-controller-ini (state from frame 201: the folder's Tab=S gives D); not on writer-hud-keys, whose `#ini` lines make S and Tab
identity bindings, which the fault leaves alone. 2 caught on ai-console (state from frame 1,882, PixTrace, the screen trace: the AI
commands run on the wrong keys). 3 caught on keys-speed-badge (PixTrace at 180 and 240, 2 cells each, GlTrace the same; the capture
ks-fast: "FAST x5"); its state trace stays the same, as expected under FixedFrameTime.
