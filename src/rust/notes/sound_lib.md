# sound_lib: round 9 notes (2026-12-17)

Module `sound_lib` of round 9 (`round9-plan.md`, lane 5): the sound library's `snd_*` layer
(`vsdk/unnamed_snd_0x5204c0.cpp`) and EAX (`vsdk/unnamed_eax_0x521e40.cpp`) in Rust
(`src/rust/pathfinding/src/sound_lib.rs`). **54 of the 72 functions ported**, all compared in check mode but two
(trace-only), 3 left in C++ (a `File` / `TextFile` local), 15 not ported (no caller in the source).

Files: `src/rust/pathfinding/src/sound_lib.rs` (the Rust), `src/decomp/modern/rust_sound_lib.cpp` (the public names,
the world-call recorder, check mode, report), `src/decomp/include/engine/rust/sound_lib_rust.h` (part 1: the units'
renames; part 2: the check build's world-call renames; the declarations), the two units (two rename blocks each, one
window around `sounds_parse_table`, `snd_sounds_initialized` global under `RUST_SOUND_LIB`, two settle sites in the EAX
unit), `tools/rust-sound_lib-difftest.mjs` with `src/rust/pathfinding/src/sound_lib/difftest.cpp` and
`difftest_root.rs`.

## Times (from `date`, 2026-12-17, EST)

| Step | Time |
|---|---|
| Start, step 0 (base 25d67f0c fast-forwarded, Sum.exe and hybrid-addrs.txt copied) | 22:12 |
| Briefs, plan, notes and the units read; request to helper_sound | 22:16 |
| End of the pre-port check | 22:25 |
| Header, rename blocks, glue written (compile clean in both modes) | 22:34 |
| Rust written, `cargo test` passes, WIP commit | 22:38 |
| First link build of the Rust (`--rust`; unresolved 1, a shim added after it started, fixed) | 22:44 |
| Difftest: 54,000 cases, 0 differences | 22:46 |
| All 54 mutants run: 53 caught; snd_get_handle's (the 0x28 name limit) missed: no name of 39-40 characters in the pool; fixed, caught | 22:55-23:00 |
| Difftest 162,000 cases, 0 differences | 23:00 |
| `--rust`, `--rust-check`, planted fault, settled builds (unresolved 0 each); acceptance request to the game agent | 23:05-23:30 |
| Strict sweep of the two units (72 match, 0 lost), `--config fixed` (VC6) | 23:33-23:40 |

## Pre-port check (rust-port.md "Before porting a module")

**Step 1, the open functions (Observed: the confidence tags and `src/decomp/vc6-matches.txt`, 2026-12-17):** all 72
written functions of the two units (58 + 14) byte-match the original (`match` in vc6-matches.txt) and every one is
tagged `exact`. No `likely`, no `unsure`, no non-matching function.

**Step 2, read against the disassembly:** nothing open to read (step 1). What the port follows is the 64-bit build, so
the x64 clang object of the unit was read instead (`clang++ -S`, the player build's flags, 2026-12-17) for the float
evaluation order of the non-trivial sums (Observed):
- `snd_get_volume` and the listener-position branch of the 3D volumes: `(gv * volume) * scale` in double, one rounding.
- `snd_calc_rolloff`: `min * vol / (rolloff * (double)0.1f)` and `1.0 / rolloff` in double, `(1 - 1/r) * min` added,
  one rounding at the return.
- `snd_calc_volume_3d`: `v *= scale` and `v /= d` are `mulss` / `divss` (a float product or quotient rounded once
  from double is the same value); `d = (dist / min - 1) * rolloff + 1` in double, rounded to float before the `!= 0`
  test; the cap `if (v >= 1) v = 1` is `minss(1, v)` (NaN passes, as in the source).
- `sound_emitter_calc_doppler`: both dot products rounded to float at dot's return, `(d1 + 600) / (600 - d2)` in
  double, the frequency converted to double directly (`cvtsi2sd`), the product truncated (`cvttsd2si`).
- The group index: `shl 37 / sar 37` of the record's dword (the 27-bit signed field).
- No C++ fix: none needed.

**Step 3, the original's undefined behaviour** (Observed by reading; what the Rust does):
- **Never-written reads, settled under `#if defined(RUST_SOUND_LIB) || defined(SETTLE_UNINIT)` (2 sites, both in the
  EAX unit):** `eax_save_props` prints the fields a failing `Get` left unwritten (the original: stack garbage), and
  `eax_load_props` sets the fields a short file left unread. Both zero the properties first in the Rust and the
  settled build. Reached only with an EAX device (none in the test folders), so no run changes. **Count: 2.**
- Unchecked indexes, kept as raw pointer arithmetic in the Rust (no index check, no panic): the handle of
  `snd_unload` (anything but -1), `snd_get_volume`, `snd_calc_volume_3d`, `sound_emitter_calc_volume`, `snd_play_3d`;
  the group field into `snd_group_volumes[4]` (any 27-bit value) and `snd_set_group_volume`'s argument;
  `sounds_parse_entry`'s index (a `sounds.tbl` of more than 640 entries writes past the table). No counter: the Rust
  never stops where the C++ would not.
- `snd_get_handle` copies the name into a 0x100-byte buffer with `strcpy`: the Rust calls the CRT's `strcpy` into a
  0x100-byte stack buffer too (unbounded on both sides).
- `level_refs` is a signed 3-bit field: `++` from 3 gives -4, `--` from -4 gives 3 (both sides; the clang object's
  truncation). The Rust mirrors the dword with masks (`maths::bf_*`, unit-tested).
- `eax_buffer_init` does not check `QueryInterface` and uses the pointer: the C++ uses an unwritten pointer on a
  failure, the Rust a null one (both crash; only with EAX on). Not settled (a crash either way).
- `eax_get_listener_props` (and so `eax_save_props`, the console command `eax_save_props`) dereferences the property
  set without a test: with no EAX device it crashes in the original too. No scenario for it.
- `snd_get_format` writes nothing when the sound is disabled or the load fails, so `snd_calc_duration` would multiply
  unwritten values: not ported (no caller).

**Step 4 (dual calls against the original): struck** (in `R9\dual\requests.md` too): every function byte-matches, so
a dual call would compare VC6 code with itself; most of them also call the DirectSound layer, which `dualcall.c`
cannot copy.

**The scope ledger** (reach-r6.md's reasons, confirmed by a name scan over `src/decomp` and `src/rust`, 2026-12-17,
excluding the two units, `snd.h` and `sound_trace.*`): no caller at all for `snd_calc_duration`,
`snd_estimate_file_duration`, `snd_get_group_volume`, `snd_get_num_playing_channels`, `snd_get_rolloff`,
`snd_is_reverb_muted`, `snd_mute_reverb`, `snd_restore_reverb`, `snd_set_group`, `snd_set_volume_in_group`,
`snd_unload_all`, `eax_stub_ret_m1`, `eax_set_decay_time`; `snd_get_duration` is called only by the first two and
`eax_is_reverb_muted` only by `snd_is_reverb_muted`. (sound_trace.cpp defines public wrappers for six of them; nothing
calls the wrappers.) Reasons that did not hold: `eax_save_props` has a caller (the console command
`cmd_eax_save_props`, level_scripts_common.cpp) and `eax_get_listener_props` is its callee: both ported (class (b)).

## How the module hooks in

- **SoundTrace keeps firing.** `modern/sound_trace.h` names the 37 game-facing functions of the two units `cpp_<name>`
  and `sound_trace.cpp`'s public wrappers call those. Part 1 of `sound_lib_rust.h` renames the ported bodies once more,
  to `sound_lib_cpp_<name>`, and the glue defines `cpp_<name>` (SoundTrace's callee) over the Rust; for the 17 ported
  functions SoundTrace does not wrap the glue defines the plain public name. The unported and left-in-C++ wrapped
  functions keep their `cpp_<name>` bodies. Calls inside the library stay inside: the Rust's `snd_play_3d` calls the
  Rust's `snd_play`, and the C++ `snd_load` it needs through the shim `sound_lib_snd_load`, which calls the body
  `cpp_snd_load`, never the logged public name, so SoundTrace sees the same calls as with the C++ (Inferred from the
  wiring; the acceptance runs show it).
- **Left in C++ but calling ported functions:** `sounds_parse_table` (a window in the unit points its two calls at the
  public names, so `--rust` runs the Rust `snd_init_sounds` / `sounds_parse_entry` there too).
- **Every call out of the library** (the DirectSound layer `ds_*` / `ds3d_*`, `sound_emitters_init`, `GetVersionEx`,
  `atexit`, EAX's `ds_get_eax_property_set` / `ds_disable_eax`) goes through the glue's recorder `sound_lib_w_*`: the
  Rust always, the units in the check build (part 2 of the header). EAX's COM calls go through the glue's
  `sound_lib_ks_*` to the property set's vtable; in the 64-bit build that object is helper_sound's proxy, so they reach
  `ds_shim_ksps_*` and DsTrace logs them on either side.
- **Data:** C++'s. `sounds[]`, the listener, the group volumes, the flags and EAX's globals keep their definitions;
  the Rust has `#[repr(C)]` mirrors with size and offset asserts (`SndSound` 0x40, `Mat` 36, `EaxProps` 0x38; the
  header asserts the C++ side). Bools are read as bytes and written 0 or 1.
- `snd_play_3d`'s `FIXED_BUILD` branch (K260 `WorldSoundVolume`, compiled in, no runtime key) is taken when the glue's
  `sound_lib_fixed_build` is 1 (FIXED_BUILD builds). No `[Fixes]` / `[Game]` / `[Cheats]` key is read by the units.

## Check mode (C++ first, the Rust replays: nothing plays twice)

Outermost calls on the game thread only (the depth guard). A call from another thread, a call while a comparison of
the module runs (ds_init's nested eax_init), or a call while helper_sound's shim recorder is on for this thread
(`ds_shim_mode() != 0`: another sound module's record or replay) runs the C++ alone and is counted (`off-thread`,
`nested`). The order, per function:
1. the snapshot of what the call can write: `sounds[]` (whole, for init, close, get_handle, page-in, release) or the
   one record (load, play, unload, free, format, parse), the listener, the flags and group volumes, EAX's globals, the
   caller's out values (`*freq`, `*a/*b/*c`, `*out`, the `TextFile` object: its cursor), `string_buffer`'s first 0x140
   bytes (get_handle's "too long" message);
2. the C++ body runs; its world calls are made and recorded (kind, arguments as words: floats by their bits, vectors by
   their components, strings by an FNV-1a hash; the result; the out values it left behind the caller's pointers;
   GetVersionEx's structure). Calls made inside a world call (the DirectSound layer calling `eax_init`) are not
   recorded: they run once, inside the C++'s call;
3. its state is kept, the snapshot written back;
4. the Rust runs; each of its world calls is matched against the next record (kind and arguments) and gets the C++'s
   result and out values; nothing is called;
5. compared: the result, the snapshot, the world calls (none missing, none extra, the same arguments). The C++'s state
   is written back: the game goes on with the C++'s.

The two functions left in C++ that the Rust calls run on both sides: `snd_load` (its `ds_load_buffer` goes through the
recorder in the check build, so the buffer is created once and the Rust's load gets the C++'s handle) and
`snd_file_exists` (a lookup that writes only its local `File`). The `TextFile` is restored before the Rust parses the
same entry again (its cursor is in the object).

EAX: compared while EAX is off (no COM call is made then: every function returns or only writes EAX's globals). With
EAX on (an EAX device), the functions that would make a COM call run the C++ alone, counted (`eax device`). None of the
test folders has an EAX device (the 64-bit `EAXDirectSoundCreate` is plain DirectSoundCreate, src/link/x64_stubs.c).
Trace-only always: `eax_save_props` (writes a file) and `eax_get_listener_props` (its Gets are unconditional).
`snd_params_equal` is the unit's static: only the Rust's `snd_get_handle` calls the Rust's, and it is compared through
`snd_get_handle`'s result and record. The same holds for four functions that nothing outside the unit calls
(Observed by grep, 2026-12-17): `snd_init_group_volumes` (snd_init), `snd_get_volume` (the plays), `snd_is_ds3d_enabled`
(snd_play_3d), `snd_calc_rolloff` (get_handle, parse_entry): inside a comparison the C++ calls its bodies and the Rust
its own, so their public names are never called. **In `--rust-check` these five show 0 C++ calls and 0 compared
calls, and stand on the C++ side's NOT CALLED line; that is expected.**

Threads (brief, "Threads"): no function of the two units is called on the stream timer thread (Observed: nothing in
`unnamed_sndstream_0x566560.cpp`, `unnamed_ds*` calls a `snd_*` function; the ds layer calls `eax_init`, `eax_close`,
`eax_buffer_init` and `eax_set_environment_by_name` from `ds_init`, `ds_close`, `ds_play` and
`ds_set_eax_environment`, all on the game thread). The recorder ignores calls from any thread but the game thread,
so an off-thread call during a comparison cannot enter the record.

The planted fault (acceptance): `--define SOUND_LIB_PLANT_FAULT` sets the glue's `sound_lib_plant_fault`; the Rust's
`snd_play` then hands **half** the volume to `ds_play`. SoundTrace logs only the `snd_*` entries, whose arguments and
results do not change, so it must stay identical; DsTrace must catch the buffer's `SetVolume` (a different
attenuation) in the first frame that plays a 2D sound. In `--rust-check` the same build would log `snd_play differs`
(the world call's volume).

Hot functions: `snd_calc_volume_3d` (1.5 million calls in round 6's survey), `snd_do_frame` and `snd_change_listener`
(0.7 million each) are compared on every call; their snapshots are 0 to 60 bytes and the record one call.

## Function ledger

Coverage classes (coverage.md): (a) reached by a scenario (reach-r6.md, Observed on the C++ build; the writer's
`writer-sound-masad-*` runs of 2026-12-17 for EAX); (b) difftest row with a caught mutant; (c) unverified. Every
ported function has a mutant in the difftest.

| Function | Ported | Check mode | Survey calls (reach-r6) | Class |
|---|---|---|---|---|
| `snd_params_equal` | yes | through `snd_get_handle` | 180,170 | (a), (b) (row `snd_get_handle`) |
| `snd_init` | yes | compared | 108 | (a), (b) |
| `snd_init_sounds` | yes | compared | 216 | (a), (b) |
| `snd_init_group_volumes` | yes | compared through its callers (no caller outside the unit) | 108 | (a), (b) |
| `snd_close` | yes | compared | 216 | (a), (b) |
| `snd_change_listener` | yes | compared | 702,351 | (a), (b) |
| `snd_do_frame` | yes | compared | 750,338 | (a), (b) |
| `snd_pause_all` | yes | compared | 19 | (a), (b) |
| `snd_unpause_all` | yes | compared | 19 | (a), (b) |
| `snd_get_handle` | yes | compared | 190,200 | (a), (b) |
| `snd_unload` | yes | compared | 6,601 | (a), (b) |
| `snd_free` | yes | compared | 6,601 | (a), (b) |
| `snd_level_page_in` | yes | compared | 292 | (a), (b) |
| `snd_level_release` | yes | compared | 286 | (a), (b) |
| `snd_play` | yes | compared | 22,483 | (a), (b) |
| `snd_get_volume` | yes | compared through its callers (no caller outside the unit) | 24,042 | (a), (b) |
| `snd_play_looping` | yes | compared | 911 | (a), (b) |
| `snd_play_streamed` | yes | compared | 118 | (a), (b) |
| `snd_play_streamed_looping` | yes | compared | 530 | (a), (b) |
| `snd_calc_volume_3d` | yes | compared | 1,487,132 | (a), (b) |
| `sound_emitter_calc_volume` | yes | compared | 0 | (b) |
| `snd_calc_pan` | yes | compared | 188,843 | (a), (b) |
| `sound_emitter_calc_pan` | yes | compared | 0 | (b) |
| `sound_emitter_calc_doppler` | yes | compared | 0 | (b) |
| `sound_emitter_calc_doppler_segment` | yes | compared | 0 | (b) |
| `snd_play_3d` | yes | compared | 21,738 | (a), (b) |
| `snd_stop` | yes | compared | 1,121 | (a), (b) |
| `snd_stop_all` | yes | compared | 292 | (a), (b) |
| `snd_stop_fade` | yes | compared | 5,282 | (a), (b) |
| `snd_is_playing` | yes | compared | 191,365 | (a), (b) |
| `snd_set_volume` | yes | compared | 166,069 | (a), (b) |
| `snd_set_pan` | yes | compared | 43,660 | (a), (b) |
| `snd_set_frequency` | yes | compared | 10,695 | (a), (b) |
| `snd_get_frequency` | yes | compared | 10,695 | (a), (b) |
| `snd_get_format` | yes | compared | 3,476 | (a), (b) |
| `snd_set_group_volume` | yes | compared | 216 | (a), (b) |
| `snd_get_sound` | yes | compared | 3,476 | (a), (b) |
| `snd_get_sound_info` | yes | compared | 1,049 | (a), (b) |
| `sounds_parse_entry` | yes | compared | 4,752 | (a), (b) |
| `snd_is_ds3d_enabled` | yes | compared through its callers (no caller outside the unit) | 21,734 | (a), (b) |
| `snd_is_eax_enabled` | yes | compared | 108 | (a), (b) |
| `snd_calc_rolloff` | yes | compared through its callers (no caller outside the unit) | 21,387 | (a), (b) |
| `snd_set_eax_environment` | yes | compared | 172 | (a), (b) |
| `eax_set_environment` | yes | compared (EAX off) | 0 | (b) |
| `eax_set_environment_by_name` | yes | compared (EAX off) | 0 | (b) |
| `eax_close` | yes | compared | 108 | (a), (b) |
| `eax_init` | yes | compared (EAX off) | 0 (round 6). `writer-sound-masad-eax` reaches `ds_get_eax_property_set`, but `ds3d_init` calls it too and the unit is listed as not reached beyond load: not shown reached | (b) |
| `eax_buffer_init` | yes | compared (EAX off) | 0 | (b) |
| `eax_mute_reverb` | yes | compared (EAX off) | 0 | (b) |
| `eax_restore_reverb` | yes | compared (EAX off) | 0 | (b) |
| `eax_save_props` | yes | trace-only | 0 | (b) |
| `eax_get_listener_props` | yes | trace-only | 0 | (b) |
| `eax_load_props` | yes | compared (EAX off) | 172 | (a), (b) |
| `eax_set_listener_props` | yes | compared (no property set) | 0 | (b) |
| `snd_load` | left in C++ (a `File` local, EH frame) | - | 147,552 | - |
| `snd_file_exists` | left in C++ (a `File` local) | - | 20,570 | - |
| `sounds_parse_table` | left in C++ (a `TextFile` local) | - | 108 | - |
| `snd_calc_duration`, `snd_estimate_file_duration` (also a `File` local), `snd_get_duration`, `snd_get_group_volume`, `snd_get_num_playing_channels`, `snd_get_rolloff`, `snd_is_reverb_muted`, `snd_mute_reverb`, `snd_restore_reverb`, `snd_set_group`, `snd_set_volume_in_group`, `snd_unload_all` | not ported: no caller | - | 0 | - |
| `eax_stub_ret_m1`, `eax_set_decay_time`, `eax_is_reverb_muted` | not ported: no caller (the last only from `snd_is_reverb_muted`) | - | 0 | - |
| the static initialisers (`cmdline_param_nosound` and its destructor, the listener's vector / matrix) | not ported: compiler-generated constructors | - | - | - |

Counts: **54 ported** (52 compared in check mode, 2 trace-only), **41 class (a)** (each also (b)), **13 class (b)**
only, **0 class (c)**; 3 left in C++; 15 not ported (and the compiler-generated initialisers).

## Results

Observed, 2026-12-17:
- `cargo test --release`: the module's two unit tests (bit fields, sums) pass.
- Difftest (`node tools/rust-sound_lib-difftest.mjs`): 162,000 cases (about 3,050 per function), **0 differences**,
  28.6 s. `--mutate all` (27,000 cases each): **54 of 54 mutants caught** after one fix to the test (the first
  snd_get_handle mutant moved the 0x28 name limit and no name of that length was in the pool; two names of 39 and 40
  characters were added). The fewest differences: snd_play_3d 5, snd_calc_volume_3d 7, sound_emitter_calc_volume 10.
- Builds (through the lock), each `unresolved 0; multiply defined 0`: x64 experimental `--rust`, `--rust-check`,
  `--rust --define SOUND_LIB_PLANT_FAULT` (`--out build/link-exp-clang-x64-rust-slplant`), `--define SETTLE_UNINIT`
  (`--out build/link-exp-clang-x64-settled`), plain x64, `--config fixed` (VC6). Strict sweep of the two units
  (`--only "unnamed_snd_0x5204c0|unnamed_eax_0x521e40"`): 72 match, **0 lost**.
- **Check mode out of the game** (`--check`, 2026-12-17/18): the units and the glue built with RUST_SOUND_LIB_CHECK, the
  test calling the glue's public names (the C++ with its world calls recorded, the Rust replaying them) against the
  C++ body alone, with the non-world stand-ins (files, parser, maths, command line) answering from their arguments.
  54,000 cases: **0 `differs` lines, the two call logs equal in every case** (each DirectSound-layer call made once:
  nothing plays twice, no buffer twice), results and states equal. The first version of this test found one fault in
  the glue (eax_init's check peeked with an extra `ds_get_eax_property_set` call; it now reads `ds_eax_property_set`),
  and the order of `sl_enter` was changed for round 9's claim (rust_glue.h job 2: nothing returns between the claim
  and `rg_begin`). `--check --mutate all`: 44 of 54 mutants caught by a `differs` line; the 10 not caught are the EAX
  functions whose mutated lines run only with EAX on, where check mode runs the C++ alone (by design, above), and the
  two trace-only ones. The plain difftest catches all 54.
- Merged before the final builds: helper_trace 3f7b748f, helper_sound f38f86fe, d00c4b26 and main bdc2540a (job 2);
  `--rust` and `--rust-check` rebuilt on e71e7003 (unresolved 0).
- In the game: not run by this porter (the game agent runs the acceptance; request in `R9\game\requests.md`).

## What the lead must run

- The merged `--rust` / `--rust-check` builds; in the scenarios check mode should log `rust sound_lib: ... 0
  differences` with the `off-thread` and `eax device` events at 0.
- Acceptance (brief, "The sound lanes"): `writer-sound-masad-ds`, `writer-sound-masad-eax`, `writer-sound-masad-nosound`
  (the writer's, 2026-12-17), state trace, SoundTrace and DsTrace identical between the settled build and `--rust`,
  `--rust-check` with no `differs`, and the planted fault (`--define SOUND_LIB_PLANT_FAULT` on `--rust`) caught by
  DsTrace and not by SoundTrace.
