// The unit groups of the data move (round 13, 2026-12-21; src/rust/notes/data-move.md): which group's switches
// (RUST_DATA_<GROUP>_AUTO / _HAND, cargo features data_<group>_auto / _hand) guard a unit's data. Shared by
// tools/link-build.mjs (--data), tools/data-to-rust.mjs and tools/data-check.mjs.
// A unit is named by its object's stem (game_new_journal = game/new_journal.cpp).

// Not moved in round 13 (the census's classes, tools/cpp-census.mjs): their data goes with their code.
const MP = /multi|_net|pxo|lobby|gamelist|gamecreate|packet|mp_|mpmenus|mlayout|gtrack|utrack|swi_|kick|ftp|http|inet|charselect|levelselect|itemtrade|chat/i;
export const unitClass = (u) => !/^(game|vsdk)_/.test(u) ? "host" : /glide|direct3d|d3d_tcache/i.test(u) ? "Direct3D, Glide"
  : /script_editor|editor_dialogs/i.test(u) ? "script editor" : MP.test(u) ? "multiplayer" : "game";

// Wave 1: ten units of different kinds.
export const FIRST = ["game_ai", "game_new_options", "game_item_paging", "game_spells", "game_gamesound", "game_level_script_eleh",
  "vsdk_frametime", "vsdk_unnamed_ix_0x53ac20", "vsdk_gr", "vsdk_console"];

// The first rule that matches a unit names its group.
const RULES = [
  ["bosses", /^game_unnamed_(ghost_rider|giant_salamanka|luminar|machival|murod|murod_oni|phoenix|pyrul|serpent|tentacle_beast|tiger|titus|evil_joseph|evil_urath)_0x/],
  ["levels", /^game_(level_scripts?(_|$)|script_internal|unnamed_(worldmap_automap|level_complete)_)/],
  ["ai", /^game_(ai$|boss_ai|pathfinding|unnamed_(ai_|avoidance|goals_doors|pfgeom|containers|handleslots))/],
  ["screens", /^game_(new_|conversation|item_paging|unnamed_(interface|icam|item_info_popup|dialogue|input|states))/],
  ["scene", /^game_(levelrender|s3d|unnamed_(render_scene|decals|lamp_glow|projectors|shadow|snow|fx|frame|alt_textures|cutscene|lobj_raycast))/],
  ["party", /^game_/],
  ["ui", /^vsdk_(ui_|window|unnamed_(ui_|key|mouse|listbox|inputbox|checkbox|progress|gadget|pickup))/],
  ["gr", /^vsdk_(gr|bmpman|targautils|unnamed_(gr_|ca_|lights|attached_lights|poly_|clip|movie))/],
  ["anim", /^vsdk_(character|skeleton|effect_mem|matrix|unnamed_(vfx|quaternion|vector|floatmath|movement|perlin|ix|vif|anim|bezier))/],
  ["engine", /^vsdk_/],
];
// editor (added 2026-12-21, stage 2, at helper_b's request): the script editor's two units, their own group; its HAND (the start-up
// objects) is helper_b's, and its unit class stays "script editor" for the census.
export const EDITOR = ["game_unnamed_script_editor_0x4de0b0", "game_unnamed_editor_dialogs_0x430bc0"];
export const GROUPS = ["first", ...RULES.map((r) => r[0]), "editor"];
export const groupOf = (u) => EDITOR.includes(u) ? "editor" : unitClass(u) !== "game" ? null : FIRST.includes(u) ? "first" : RULES.find((r) => r[1].test(u))[0];

// --data LIST: "first_auto,ui_hand", "auto" (every group's AUTO), "all". Returns the sorted switch names, or throws.
// A group's HAND brings its AUTO with it (2026-12-21, the lead after data_c: hand objects point at file statics that only the AUTO half
// exports, engine_hand at two of them); parseData(list, added) lists the AUTO switches it added.
export const SWITCHES = GROUPS.flatMap((g) => [`${g}_auto`, `${g}_hand`]);
export function parseData(list, added = []) {
  const out = new Set();
  for (const n of (list || "").split(",").map((s) => s.trim().toLowerCase()).filter(Boolean)) {
    if (n === "all") SWITCHES.forEach((s) => out.add(s));
    else if (n === "auto") SWITCHES.filter((s) => s.endsWith("_auto")).forEach((s) => out.add(s));
    else if (SWITCHES.includes(n)) out.add(n);
    else throw new Error(`unknown data switch ${n} (auto, all, ${SWITCHES.join(", ")})`);
  }
  if (!out.size) throw new Error("no data switch given");
  for (const h of [...out].filter((x) => x.endsWith("_hand"))) { const a = h.replace(/_hand$/, "_auto"); if (!out.has(a)) { out.add(a); added.push(a); } }
  return SWITCHES.filter((s) => out.has(s));
}
