// src/rust/pathfinding/src/boss_ai/gen-shims.mjs (2026-12-14): the list of the 171 per-boss functions boss_ai.cpp calls, by kind;
// writes the glue's shims (C++), the Rust extern block and the name list: node gen-shims.mjs SHIMS.cpp SHIMS.rs NAMES.txt
// (pasted into modern/rust_boss_ai.cpp and boss_ai.rs). gen-mocks.mjs reads the same list.
// Generates the per-boss shims of the boss_ai glue (C++) and their Rust declarations.
import { writeFileSync } from "node:fs";
const K = {
  A:   { c: (n) => `void rs_cb_ba_${n}(ai_state *s) { s->${n}(); }`, r: (n) => `fn rs_cb_ba_${n}(s: *mut ai_state);` },
  AB:  { c: (n) => `bool rs_cb_ba_${n}(ai_state *s) { return s->${n}(); }`, r: (n) => `fn rs_cb_ba_${n}(s: *mut ai_state) -> bool;` },
  V:   { c: (n) => `void rs_cb_ba_${n}() { ${n}(); }`, r: (n) => `fn rs_cb_ba_${n}();` },
  C:   { c: (n) => `void rs_cb_ba_${n}(Character *c) { ${n}(c); }`, r: (n) => `fn rs_cb_ba_${n}(c: *mut Character);` },
  CC:  { c: (n) => `void rs_cb_ba_${n}(Character *a, Character *b) { ${n}(a, b); }`, r: (n) => `fn rs_cb_ba_${n}(a: *mut Character, b: *mut Character);` },
  B_CI:{ c: (n) => `bool rs_cb_ba_${n}(Character *c, int i) { return ${n}(c, i); }`, r: (n) => `fn rs_cb_ba_${n}(c: *mut Character, i: i32) -> bool;` },
  B_II:{ c: (n) => `bool rs_cb_ba_${n}(int a, int b) { return ${n}(a, b); }`, r: (n) => `fn rs_cb_ba_${n}(a: i32, b: i32) -> bool;` },
  I_CC:{ c: (n) => `int rs_cb_ba_${n}(Character *a, Character *b) { return ${n}(a, b); }`, r: (n) => `fn rs_cb_ba_${n}(a: *mut Character, b: *mut Character) -> i32;` },
  B_CC:{ c: (n) => `bool rs_cb_ba_${n}(Character *a, Character *b) { return ${n}(a, b); }`, r: (n) => `fn rs_cb_ba_${n}(a: *mut Character, b: *mut Character) -> bool;` },
  B0:  { c: (n) => `bool rs_cb_ba_${n}() { return ${n}(); }`, r: (n) => `fn rs_cb_ba_${n}() -> bool;` },
  I0:  { c: (n) => `int rs_cb_ba_${n}() { return ${n}(); }`, r: (n) => `fn rs_cb_ba_${n}() -> i32;` },
  B_I: { c: (n) => `bool rs_cb_ba_${n}(int i) { return ${n}(i); }`, r: (n) => `fn rs_cb_ba_${n}(i: i32) -> bool;` },
  C_A: { c: (n) => `void rs_cb_ba_${n}(Character *c, int *a) { ${n}(c, a); }`, r: (n) => `fn rs_cb_ba_${n}(c: *mut Character, a: *mut i32);` },
  I_C: { c: (n) => `int rs_cb_ba_${n}(Character *c) { return ${n}(c); }`, r: (n) => `fn rs_cb_ba_${n}(c: *mut Character) -> i32;` },
  B_C: { c: (n) => `bool rs_cb_ba_${n}(Character *c) { return ${n}(c); }`, r: (n) => `fn rs_cb_ba_${n}(c: *mut Character) -> bool;` },
  F_C: { c: (n) => `float rs_cb_ba_${n}(Character *c) { return ${n}(c); }`, r: (n) => `fn rs_cb_ba_${n}(c: *mut Character) -> f32;` },
  B_CF:{ c: (n) => `bool rs_cb_ba_${n}(Character *c, float *f) { return ${n}(c, f); }`, r: (n) => `fn rs_cb_ba_${n}(c: *mut Character, f: *mut f32) -> bool;` },
  T:   { c: (n) => `void rs_cb_ba_${n}(boss_target *t) { ${n}(t); }`, r: (n) => `fn rs_cb_ba_${n}(t: *mut boss_target);` },
  C_T: { c: (n) => `void rs_cb_ba_${n}(Character *b, boss_target *t) { ${n}(b, t); }`, r: (n) => `fn rs_cb_ba_${n}(b: *mut Character, t: *mut boss_target);` },
};
const bosses = ["luminar", "tiger", "giant_salamanka", "serpent", "phoenix", "ghost", "tentacle_beast", "titus", "pyrul", "murod_oni", "murod", "evil_urath", "evil_joseph", "machival"];
const spec = {
  A: [...bosses.map((b) => (b === "ghost" ? "ghost_rider" : b) + "_boss_load"),
      "tiger_check_stage", "giant_salamanka_check_stage", "serpent_check_stage", "serpent_part_check_timeout", "phoenix_check_stage",
      "ghost_update_stage", "tentacle_beast_check_stage", "titus_check_stage", "pyrul_check_stage", "murod_oni_check_stage",
      "murod_check_stage", "evil_urath_check_stage", "evil_urath_hold_height", "evil_joseph_check_stage", "evil_joseph_check_stage_b",
      "machival_check_stage", ...bosses.map((b) => b + "_ai_idle"), ...bosses.map((b) => b + "_ai_frame")],
  AB: ["tiger_seat_rider", "serpent_seat_rider", "phoenix_seat_rider", "ghost_seat_rider"],
  V: ["luminar_free_bitmap", "tiger_unload", "giant_salamanka_free_bitmap", "serpent_unload", "ghost_unload", "phoenix_unload",
      "tentacle_beast_unload", "titus_unload", "pyrul_unload", "murod_oni_unload", "murod_unload", "evil_urath_unload",
      "evil_joseph_unload", "machival_unload", "ghost_revive_minions", "level_page_in_textures"],
  B_CI: ["titus_cast_special", "pyrul_cast_special", "phoenix_cast_special", "ghost_cast_special", "evil_joseph_cast_special", "murod_oni_cast_special"],
  B_II: ["giant_salamanka_move_has_spell"],
  CC: ["titus_knock_down_party", "pyrul_fire_attack", "phoenix_special_strike", "ghost_fire_attack", "evil_joseph_fire_attack",
       "giant_salamanka_fire_attack", "murod_oni_fire_attack", "machival_knock_down_party"],
  I_CC: ["tiger_move_in_range", "giant_salamanka_target_in_reach"],
  B_CC: ["serpent_move_in_range", "tentacle_target_in_reach", "titus_hold_attack", "luminar_hold_attack"],
  B0: ["murod_oni_move_is_kick", "giant_salamanka_move_pushes", "giant_salamanka_move_knocks_down"],
  B_I: ["giant_salamanka_stage_attack_enabled"],
  C_A: ["tiger", "serpent", "phoenix", "ghost"].flatMap((b) => [`${b}_anim_remap_in`, `${b}_anim_remap_out`]),
  I0: ["evil_joseph_get_attack_move_id", "machival_get_attack_kind"],
  I_C: ["serpent_part_index", "tentacle_get_attack_kind", "titus_get_attack_kind", "ghost_is_own_move", "pyrul_is_own_move", "murod_oni_get_attack_kind"],
  C: [...["serpent", "tiger", "phoenix", "ghost"].flatMap((b) => [`${b}_set_ride_anims`, `${b}_script_hook`, `${b}_set_foot_anims`, `${b}_dismount`]),
      "luminar_frame_hook", "tentacle_beast_frame_hook", "luminar_delay_next_attack", "tiger_move_done_hook", "boss_part_deactivate",
      "serpent_whip_resolve_hit", "ghost_resolve_hit", "tentacle_apply_area_hits", "titus_apply_area_hits", "pyrul_resolve_hit",
      "murod_oni_apply_area_hits", "machival_apply_area_hits"],
  F_C: ["titus_get_attack_reach", "pyrul_move_range"],
  B_CF: ["tiger_get_attack_range", "phoenix_get_attack_range"],
  B_C: ["serpent_whip_test", "tentacle_collect_area_hits", "titus_collect_area_hits", "ghost_attack_test", "pyrul_attack_test_class0",
        "pyrul_attack_test_class2", "murod_oni_collect_area_hits", "machival_attack_test", "machival_collect_area_hits", "tiger_move_trigger"],
  T: ["titus_filter_target"],
  C_T: ["pyrul_target_filter", "murod_oni_evaluate_target", "murod_filter_target", "evil_urath_filter_target", "ghost_target_flags",
        "evil_joseph_filter_target", "machival_filter_target", "serpent_evaluate_target", "phoenix_evaluate_target"],
};
const c = [], r = [], names = [];
for (const [k, ns] of Object.entries(spec)) for (const n of ns) { c.push(K[k].c(n)); r.push("        " + K[k].r(n)); names.push(n); }
writeFileSync(process.argv[2], c.join("\n") + "\n");
writeFileSync(process.argv[3], r.join("\n") + "\n");
writeFileSync(process.argv[4], names.join("\n") + "\n");
console.log(names.length, "shims");
