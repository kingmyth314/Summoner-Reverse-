// Standalone link of the decompiled source: every unit of src/decomp compiled with its VC6 flags (vc6-flags.txt),
// plus the link support in src/link (DirectX 7 GUIDs, import-library stubs for binkw32.dll and EAX.DLL, the
// temporary libjpeg stub), linked against VC6's libraries into build/link/Sum-rebuilt.exe.
//
//   node tools/link-build.mjs [--config shipped|fixed|experimental] [--recompile] [--force] [--define NAME ...] [--out DIR]
//                             [--compiler clang [--arch x64 [--rust | --rust-check | --retire M1,M2|all] [--profile-units U1,U2]]]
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
import { cargoBuildRust, INSTRUMENTS, HOST_PARTS } from "./rust-build.mjs";
import { writeX64AddrTable } from "./addr-table.mjs";
import { OBJECTS_ALIASES } from "./retire-aliases-objects.mjs";
import { parseData, SWITCHES } from "./data-groups.mjs";
import { CHARACTER_ALIASES } from "./retire-aliases-characters.mjs";
import systemAliases from "./retire-aliases-system.mjs";
import { createHash } from "node:crypto";
import { screenAliases } from "./retire-aliases-screens.mjs";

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
// --retire M1,M2 (round 6, the retirement pilot, 2026-12-16; round 7 made it a table of modules, 2026-12-16;
// src/rust/notes/retire.md): a --rust build without the C++ of the listed modules. Each defines RUST_<M>_RETIRED, under
// which the module's unit(s) compile none of their ported functions (no cpp_* reference copies) and its glue no
// forwarders and no check code; the public names the rest of the game calls are linked straight to the Rust exports by
// lld's /alternatename (RETIRE[M].aliases), and the address table gets their rows from the Rust names. Implies --rust;
// not with --rust-check (a retired module has no C++ to compare with). Own output folder and exe name (suffix
// -rust-retire-<m1>-<m2>), so no other build changes. The modules are then checked across two exes: this one against
// the settled reference build (--define SETTLE_UNINIT). A row: the define; the unit(s), glue and header (paths under
// src/decomp; the link reports the .text the units and the glue keep); the aliases, [qualified name as lld's map lists
// it, Itanium-mangled symbol the C++ callers use, Rust export]. Every forwarder of the normal --rust glue is a lone tail
// call (jmp rs_<name>), so the rows can be generated from that glue object (llvm-objdump -d -r; retire.md, "Round 7").
// Round 11 (2026-12-19): bodiesOnly rows. The module's reference bodies are compiled out (#ifndef RUST_<M>_RETIRED around the
// rename windows; combat: its hooks return at once, combat_rust.h), its glue keeps the one-jump forwarders, so no alias is needed.
const bodiesOnly = (M, units) => ({ define: `RUST_${M}_RETIRED`, units, glue: `modern/rust_${M.toLowerCase()}.cpp`, aliases: [] });
// Round 15 stage 2 (2026-12-23): a module whose whole glue file leaves the retired build has its public names as aliases too; long lists are files,
// tools/retire-aliases/<module>.txt, a row a line: qualified name, C++ symbol, Rust export, between tabs.
const aliasFile = (m) => readFileSync(join(repo, "tools", "retire-aliases", `${m}.txt`), "latin1").split(/\r?\n/).filter(Boolean).map((l) => l.split("\t"));
const RETIRE = {
  ai_combat: { ...bodiesOnly("AI_COMBAT", ["game/unnamed_ai_combat_0x4bce60.cpp"]), aliases: aliasFile("ai_combat") },
  ai_groups: { ...bodiesOnly("AI_GROUPS", ["game/unnamed_ai_groups_0x492b00.cpp"]), aliases: aliasFile("ai_groups") },
  ai_think: { ...bodiesOnly("AI_THINK", ["game/unnamed_ai_think_0x4b5140.cpp"]), aliases: aliasFile("ai_think") },
  automap: { ...bodiesOnly("AUTOMAP", ["game/new_automap.cpp", "game/unnamed_worldmap_automap_0x42f1e0.cpp"]), aliases: screenAliases.automap },
  avoidance: { ...bodiesOnly("AVOIDANCE", ["game/unnamed_avoidance_0x4a6710.cpp"]), aliases: aliasFile("avoidance") },
  characterinfo: { ...bodiesOnly("CHARACTERINFO", ["game/characterinfo.cpp"]), aliases: CHARACTER_ALIASES.characterinfo },
  character_instance: { ...bodiesOnly("CHARACTER_INSTANCE", ["vsdk/character_instance.cpp"]), aliases: CHARACTER_ALIASES.character_instance },
  combat: { ...bodiesOnly("COMBAT", ["game/combat.cpp"]), aliases: CHARACTER_ALIASES.combat },
  conversation: bodiesOnly("CONVERSATION", ["game/conversation.cpp", "game/conversationctl.cpp"]),
  cutscene: bodiesOnly("CUTSCENE", ["game/unnamed_cutscene_0x434900.cpp"]),
  dialogue: { ...bodiesOnly("DIALOGUE", ["game/new_dialogue.cpp", "game/unnamed_dialogue_box_0x4d6660.cpp", "game/unnamed_dialogue_table_0x4feb50.cpp"]), aliases: OBJECTS_ALIASES.dialogue },
  effect_mem: { ...bodiesOnly("EFFECT_MEM", ["vsdk/effect_mem.cpp"]), aliases: [
    ["cmd_show_effect_mem", "_Z19cmd_show_effect_memv", "rs_effect_mem_cmd_show_effect_mem"],
    ["vfx_find_name", "_Z13vfx_find_namePKc", "rs_effect_mem_vfx_find_name"],
    ["effect_get_base", "_Z15effect_get_basei", "rs_effect_mem_effect_get_base"],
    ["effects_find_base", "_Z17effects_find_basePKc", "rs_effect_mem_effects_find_base"],
    ["effect_base_set_info", "_Z20effect_base_set_infojtiit", "rs_effect_mem_effect_base_set_info"],
    ["effects_reset_level", "_Z19effects_reset_levelv", "rs_effect_mem_effects_reset_level"],
    ["effects_stub_ret1", "_Z17effects_stub_ret1v", "rs_effect_mem_effects_stub_ret1"],
    ["effects_base_is_resident", "_Z24effects_base_is_residentPKc", "rs_effect_mem_effects_base_is_resident"],
  ] },
  evil_joseph: bodiesOnly("EVIL_JOSEPH", ["game/unnamed_cutscene_camera_0x493e50.cpp", "game/unnamed_evil_joseph_0x4c3470.cpp"]),
  files: bodiesOnly("FILES", ["game/summoner_cd.cpp", "vsdk/cmdline.cpp", "vsdk/file_packfile.cpp", "vsdk/registry.cpp", "vsdk/stringpool.cpp", "vsdk/unnamed_build_stamp_0x52f450.cpp", "vsdk/unnamed_crc32_0x5520d0.cpp", "vsdk/unnamed_linefile_0x558340.cpp"]),
  fx: { ...bodiesOnly("FX", ["game/unnamed_fx_0x489c40.cpp"]), aliases: CHARACTER_ALIASES.fx },
  gameplay: { ...bodiesOnly("GAMEPLAY", ["game/gameplay.cpp", "game/unnamed_experience_0x489930.cpp"]), aliases: CHARACTER_ALIASES.gameplay },
  gametarget: { ...bodiesOnly("GAMETARGET", ["game/gametarget.cpp"]), aliases: aliasFile("gametarget") },
  goals_doors: { ...bodiesOnly("GOALS_DOORS", ["game/unnamed_goals_doors_0x475180.cpp"]), aliases: aliasFile("goals_doors") },
  gr2d: { ...bodiesOnly("GR2D", ["vsdk/gr.cpp", "vsdk/gr_font.cpp"]), aliases: [
    ["cmd_level_fog", "_Z13cmd_level_fogv", "rs_gr2d_cmd_level_fog"],
    ["cmd_alpha_fog", "_Z13cmd_alpha_fogv", "rs_gr2d_cmd_alpha_fog"],
    ["cmd_gr_show_stats", "_Z17cmd_gr_show_statsv", "rs_gr2d_cmd_gr_show_stats"],
    ["cmd_antialiasing", "_Z16cmd_antialiasingv", "rs_gr2d_cmd_antialiasing"],
    ["gr_set_vsync", "_Z12gr_set_vsyncb", "rs_gr2d_set_vsync"],
    ["gr_screen_width", "_Z15gr_screen_widthv", "rs_gr2d_screen_width"],
    ["gr_screen_height", "_Z16gr_screen_heightv", "rs_gr2d_screen_height"],
    ["Color::set", "_ZN5Color3setEiiii", "rs_gr2d_color_set"],
    ["gr::reset_clip", "_ZN2gr10reset_clipEv", "rs_gr2d_reset_clip"],
    ["gr_page_in", "_Z10gr_page_inii", "rs_gr2d_page_in"],
    ["gr_flip", "_Z7gr_flipv", "rs_gr2d_flip"],
    ["gr_zbuffer_clear", "_Z16gr_zbuffer_clearb", "rs_gr2d_zbuffer_clear"],
    ["gr_set_color", "_Z12gr_set_coloriiii", "rs_gr2d_set_color"],
    ["gr_set_color_ptr", "_Z16gr_set_color_ptrP5Color", "rs_gr2d_set_color_ptr"],
    ["gr_bitmap_stretched", "_Z19gr_bitmap_stretchediiiiiiiiiN2gr4ModeE", "rs_gr2d_bitmap_stretched"],
    ["gr_bitmap", "_Z9gr_bitmapiiiN2gr4ModeE", "rs_gr2d_bitmap"],
    ["gr_line", "_Z7gr_lineffffN2gr4ModeE", "rs_gr2d_line"],
    ["gr_rect", "_Z7gr_rectiiiiN2gr4ModeEf", "rs_gr2d_rect"],
    ["gr_set_fog", "_Z10gr_set_fogbiiiff", "rs_gr2d_set_fog"],
    ["gr_set_tint", "_Z11gr_set_tintbfff", "rs_gr2d_set_tint"],
    ["rgb_to_lightened_grey", "_Z21rgb_to_lightened_greyfff", "rs_gr2d_rgb_to_lightened_grey"],
    ["gr_set_antialias", "_Z16gr_set_antialiasb", "rs_gr2d_set_antialias"],
    ["gr_set_alpha_test", "_Z17gr_set_alpha_testb", "rs_gr2d_set_alpha_test"],
    ["gr_font_is_whitespace", "_Z21gr_font_is_whitespacec", "rs_gr2d_font_is_whitespace"],
    ["gr_font_is_space", "_Z16gr_font_is_spacec", "rs_gr2d_font_is_space"],
    ["gr_get_font_height", "_Z18gr_get_font_heighti", "rs_gr2d_get_font_height"],
    ["gr_get_string_size", "_Z18gr_get_string_sizePiS_PKcii", "rs_gr2d_get_string_size"],
    ["gr_string", "_Z9gr_stringiiPKciN2gr4ModeE", "rs_gr2d_string"],
    ["gr_split_str", "_Z12gr_split_strPiS_PKciici", "rs_gr2d_split_str"],
  ] },
  gr3d: { ...bodiesOnly("GR3D", ["vsdk/unnamed_clip_0x5590b0.cpp", "vsdk/unnamed_gr_3d_0x50d9b0.cpp", "vsdk/unnamed_gr_poly_0x5450c0.cpp", "vsdk/unnamed_poly_clip_0x5519c0.cpp", "vsdk/unnamed_poly_split_0x55f110.cpp"]), aliases: [
    ["gr_setup_3d", "_Z11gr_setup_3dP6matrixP7vector3fbi", "rs_gr3d_setup_3d"],
    ["gr_rotate_vertex", "_Z16gr_rotate_vertexP9gr_vertexPK7vector3", "rs_gr3d_rotate_vertex"],
    ["gr_project_vertex", "_Z17gr_project_vertexP9gr_vertex", "rs_gr3d_project_vertex"],
    ["gr_check_normal_facing", "_Z22gr_check_normal_facingPK7vector3S1_", "rs_gr3d_check_normal_facing"],
    ["gr_clip_polygon", "_Z15gr_clip_polygonPP9gr_vertexS1_PiPh", "rs_gr3d_clip_polygon"],
    ["bbox_from_points", "_Z16bbox_from_pointsP7vector3S0_PKS_S2_", "rs_gr3d_bbox_from_points"],
    ["bbox_get_corner", "_Z15bbox_get_cornerP7vector3iPKS_S2_", "rs_gr3d_bbox_get_corner"],
    ["bbox_corner_indices_from_normal", "_Z31bbox_corner_indices_from_normalPK7vector3PiS2_", "rs_gr3d_bbox_corner_indices"],
    ["plane_classify_point", "_Z20plane_classify_pointPK5planePK7vector3f", "rs_gr3d_plane_classify_point"],
    ["polygon_touches_planes", "_Z22polygon_touches_planesiPK7vector3PK5planeif", "rs_gr3d_polygon_touches_planes"],
    ["gr_poly_begin", "_Z13gr_poly_beginbfibf", "rs_gr3d_poly_begin"],
    ["gr_poly_set_texture", "_Z19gr_poly_set_textureN2gr4ModeEihhhhi", "rs_gr3d_poly_set_texture"],
    ["gr_poly_end", "_Z11gr_poly_endv", "rs_gr3d_poly_end"],
    ["gr_poly_buffer_flush", "_Z20gr_poly_buffer_flushv", "rs_gr3d_buf_flush"],
  ] },
  hud: { ...bodiesOnly("HUD", ["game/new_hud.cpp"]), aliases: screenAliases.hud },
  inventory: { ...bodiesOnly("INVENTORY", ["game/new_inventory.cpp", "game/unnamed_item_info_popup_0x418580.cpp"]), aliases: screenAliases.inventory },
  items: { ...bodiesOnly("ITEMS", ["game/items.cpp"]), aliases: CHARACTER_ALIASES.items },
  late_bosses: { ...bodiesOnly("LATE_BOSSES", ["game/unnamed_evil_urath_0x4c4170.cpp", "game/unnamed_luminar_0x4c8d10.cpp", "game/unnamed_titus_0x4c20e0.cpp"]), aliases: aliasFile("late_bosses") },
  level_load: { ...bodiesOnly("LEVEL_LOAD", ["game/s3d.cpp", "game/unnamed_alt_textures_0x4aac10.cpp", "game/unnamed_frame_0x4323e0.cpp"]), aliases: aliasFile("level_load") },
  lights: { ...bodiesOnly("LIGHTS", ["vsdk/unnamed_attached_lights_0x51fb10.cpp", "vsdk/unnamed_ca_render_0x520420.cpp", "vsdk/unnamed_lights_0x51e070.cpp"]), aliases: [
    ["light_create_point", "_Z18light_create_pointPK7vector3ffffffb", "rs_lights_create_point"],
    ["light_get", "_Z9light_geti", "rs_lights_get"],
    ["light_create_spot", "_Z17light_create_spotPK7vector3S1_ffffffffbiPK10quaternion", "rs_lights_create_spot"],
    ["lights_select_nearest", "_Z21lights_select_nearestiPK7vector3f", "rs_lights_select_nearest"],
    ["lights_shade_vertices", "_Z21lights_shade_verticesPhS_S_PK7vector3S2_bbi", "rs_lights_shade_vertices"],
    ["attached_light_create", "_Z21attached_light_createPK7vector3ffffff", "rs_lights_attached_create"],
  ] },
  listbox: { ...bodiesOnly("LISTBOX", ["vsdk/unnamed_listbox_0x52ca60.cpp"]), aliases: OBJECTS_ALIASES.listbox },   // round 13 (2026-12-21)
  ls_common: bodiesOnly("LS_COMMON", ["game/level_scripts_common.cpp", "game/script_internal.cpp"]),
  ls_core: bodiesOnly("LS_CORE", ["game/level_scripts.cpp"]),
  mainmenu: { ...bodiesOnly("MAINMENU", ["game/new_mainmenu.cpp"]), aliases: screenAliases.mainmenu },
  matrix: { ...bodiesOnly("MATRIX", ["vsdk/matrix.cpp"]), aliases: [
    ["matrix::set_from_sincos", "_ZN6matrix15set_from_sincosEffffff", "rs_matrix_set_from_sincos"],
    ["matrix::set_from_angles", "_ZN6matrix15set_from_anglesEfff", "rs_matrix_set_from_angles"],
    ["matrix::set_from_axis_angle", "_ZN6matrix19set_from_axis_angleERK7vector3f", "rs_matrix_set_from_axis_angle"],
    ["matrix::extract_angles", "_ZNK6matrix14extract_anglesEPfS0_S0_", "rs_matrix_extract_angles"],
    ["matrix::make_identity", "_ZN6matrix13make_identityEv", "rs_matrix_make_identity"],
    ["matrix::set_from_forward", "_ZN6matrix16set_from_forwardERK7vector3", "rs_matrix_set_from_forward"],
  ] },
  options: { ...bodiesOnly("OPTIONS", ["game/new_options.cpp"]), aliases: screenAliases.options },
  party_inventory: { ...bodiesOnly("PARTY_INVENTORY", ["game/unnamed_party_inventory_0x46b460.cpp"]), aliases: CHARACTER_ALIASES.party_inventory },
  pathfinding: { ...bodiesOnly("PATHFINDING", ["game/pathfinding.cpp"]), aliases: aliasFile("pathfinding") },
  player: { ...bodiesOnly("PLAYER", ["game/player.cpp"]), aliases: CHARACTER_ALIASES.player },
  pyrul_machival: { ...bodiesOnly("PYRUL_MACHIVAL", ["game/unnamed_machival_0x4c0c40.cpp", "game/unnamed_pyrul_0x4b87c0.cpp"]), aliases: aliasFile("pyrul_machival") },
  render_scene: { ...bodiesOnly("RENDER_SCENE", ["game/unnamed_render_scene_0x481680.cpp"]), aliases: [
    ["cmd_lod_dist", "_Z12cmd_lod_distv", "rs_render_scene_cmd_lod_dist"],
    ["cmd_main_lod_dist", "_Z17cmd_main_lod_distv", "rs_render_scene_cmd_main_lod_dist"],
    ["cmd_render_level", "_Z16cmd_render_levelv", "rs_render_scene_cmd_render_level"],
    ["cmd_render_characters", "_Z21cmd_render_charactersv", "rs_render_scene_cmd_render_characters"],
    ["cmd_render_effects", "_Z18cmd_render_effectsv", "rs_render_scene_cmd_render_effects"],
    ["cmd_set_fog", "_Z11cmd_set_fogv", "rs_render_scene_cmd_set_fog"],
    ["cmd_Cull_ground", "_Z15cmd_Cull_groundv", "rs_render_scene_cmd_Cull_ground"],
    ["cmd_Cull_ground_too", "_Z19cmd_Cull_ground_toov", "rs_render_scene_cmd_Cull_ground_too"],
    ["hover_tint_set_object", "_Z21hover_tint_set_objectP3objfff", "rs_render_scene_hover_tint_set_object"],
    ["hover_tint_set_character", "_Z24hover_tint_set_characterP4lobjfff", "rs_render_scene_hover_tint_set_character"],
    ["levelrender_level_load", "_Z22levelrender_level_loadv", "rs_render_scene_levelrender_level_load"],
  ] },
  saveload: { ...bodiesOnly("SAVELOAD", ["game/new_saveload.cpp"]), aliases: screenAliases.saveload },
  scene_effects: { ...bodiesOnly("SCENE_EFFECTS", ["game/unnamed_decals_0x4bbe80.cpp", "game/unnamed_lamp_glow_0x4c0a40.cpp", "game/unnamed_projectors_0x4c0250.cpp", "game/unnamed_shadows_0x4a37d0.cpp", "game/unnamed_shadow_table_0x487440.cpp", "game/unnamed_snow_0x4946a0.cpp"]), aliases: aliasFile("scene_effects") },
  serpent: { ...bodiesOnly("SERPENT", ["game/unnamed_serpent_0x495290.cpp"]), aliases: aliasFile("serpent") },
  shops: { ...bodiesOnly("SHOPS", ["game/item_paging.cpp", "game/new_buysell.cpp"]), aliases: screenAliases.shops },
  side_screens: { ...bodiesOnly("SIDE_SCREENS", ["game/new_assess.cpp", "game/new_credits.cpp", "game/new_journal.cpp", "game/new_tutorial.cpp"]), aliases: screenAliases.side_screens },
  skeleton: { ...bodiesOnly("SKELETON", ["vsdk/character.cpp", "vsdk/skeleton.cpp"]), aliases: CHARACTER_ALIASES.skeleton },
  skill_spell: { ...bodiesOnly("SKILL_SPELL", ["game/new_skill.cpp", "game/new_spell.cpp"]), aliases: screenAliases.skill_spell },
  small_bosses: { ...bodiesOnly("SMALL_BOSSES", ["game/unnamed_giant_salamanka_0x4c8030.cpp", "game/unnamed_murod_0x4c5140.cpp", "game/unnamed_murod_oni_0x4c5c20.cpp"]), aliases: aliasFile("small_bosses") },
  spells: { ...bodiesOnly("SPELLS", ["game/spells.cpp"]), aliases: CHARACTER_ALIASES.spells },
  status: { ...bodiesOnly("STATUS", ["game/new_status.cpp"]), aliases: screenAliases.status },
  tentacle: { ...bodiesOnly("TENTACLE", ["game/unnamed_tentacle_beast_0x4c6480.cpp"]), aliases: aliasFile("tentacle") },
  tiger: { ...bodiesOnly("TIGER", ["game/unnamed_tiger_0x499e50.cpp"]), aliases: aliasFile("tiger") },
  ui_core: { ...bodiesOnly("UI_CORE", ["game/unnamed_icam_0x410760.cpp", "game/unnamed_interface_0x411270.cpp"]), aliases: screenAliases.ui_core },
  ui_screens: { ...bodiesOnly("UI_SCREENS", ["game/new_help.cpp", "game/new_playmenu.cpp"]), aliases: screenAliases.ui_screens },
  ui_widgets: { ...bodiesOnly("UI_WIDGETS", ["vsdk/ui_container.cpp", "vsdk/unnamed_checkbox_0x553ba0.cpp", "vsdk/unnamed_inputbox_0x5521a0.cpp", "vsdk/unnamed_ui_element_0x542cd0.cpp", "vsdk/unnamed_ui_manager_0x52f570.cpp", "vsdk/unnamed_ui_slider_0x55e040.cpp"]), aliases: OBJECTS_ALIASES.ui_widgets },
  vfx_lines: { ...bodiesOnly("VFX_LINES", ["vsdk/unnamed_gr_line_0x53e520.cpp", "vsdk/unnamed_vfx_channel_0x55b440.cpp", "vsdk/unnamed_vfx_dummy_0x55fc70.cpp", "vsdk/unnamed_vfx_material_0x564d70.cpp"]), aliases: [
    ["gr_line_3d", "_Z10gr_line_3dP9gr_vertexS0_N2gr4ModeE", "rs_vfx_lines_line_3d"],
    ["cmd_use_buffered_alpha_polys", "_Z28cmd_use_buffered_alpha_polysv", "rs_vfx_lines_cmd_buffered"],
    ["gr_poly", "_Z7gr_polyiPP9gr_vertexN2gr4ModeEbf", "rs_vfx_lines_poly"],
    ["gr_bitmap_3d", "_Z12gr_bitmap_3dP7vector3ffN2gr4ModeE", "rs_vfx_lines_bitmap_3d"],
    ["gr_bitmap_3d_oriented", "_Z21gr_bitmap_3d_orientedPK7vector3fffN2gr4ModeE", "rs_vfx_lines_bitmap_3d_oriented"],
    ["gr_line_quad_3d", "_Z15gr_line_quad_3dPK7vector3S1_fN2gr4ModeE", "rs_vfx_lines_line_quad_3d"],
  ] },
  visibility_states: { ...bodiesOnly("VISIBILITY_STATES", ["game/pathfinding_visibility.cpp", "game/unnamed_states_0x431870.cpp"]), aliases: aliasFile("visibility_states") },
  khosani_lab: {
    define: "RUST_KHOSANI_LAB_RETIRED",
    units: ["game/level_script_khosani_lab.cpp"], glue: "modern/rust_khosani_lab.cpp", header: "include/engine/rust/khosani_lab_rust.h",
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
  phoenix: {
    define: "RUST_PHOENIX_RETIRED",
    units: ["game/unnamed_phoenix_0x497ac0.cpp"], glue: "modern/rust_phoenix.cpp", header: "include/engine/rust/phoenix_rust.h",
    aliases: [
      ["cmd_phoenix_stage", "_Z17cmd_phoenix_stagev", "rs_cmd_phoenix_stage"],
      ["cmd_phoenix_unlink", "_Z18cmd_phoenix_unlinkv", "rs_cmd_phoenix_unlink"],
      ["phoenix_find_rider", "_Z18phoenix_find_riderv", "rs_phoenix_find_rider"],
      ["cmd_phoenix_solo", "_Z16cmd_phoenix_solov", "rs_cmd_phoenix_solo"],
      ["cmd_phoenix_combat", "_Z18cmd_phoenix_combatv", "rs_cmd_phoenix_combat"],
      ["ai_state::phoenix_set_dive_point", "_ZN8ai_state22phoenix_set_dive_pointEv", "rs_phoenix_set_dive_point"],
      ["ai_state::phoenix_reposition_update", "_ZN8ai_state25phoenix_reposition_updateEv", "rs_phoenix_reposition_update"],
      ["ai_state::phoenix_wander_update", "_ZN8ai_state21phoenix_wander_updateEv", "rs_phoenix_wander_update"],
      ["phoenix_timer_c4_set_random", "_Z27phoenix_timer_c4_set_randomii", "rs_phoenix_timer_c4_set_random"],
      ["ai_state::phoenix_end_move_3a", "_ZN8ai_state19phoenix_end_move_3aEv", "rs_phoenix_end_move_3a"],
      ["ai_state::phoenix_end_move_3b", "_ZN8ai_state19phoenix_end_move_3bEv", "rs_phoenix_end_move_3b"],
      ["ai_state::phoenix_seat_rider", "_ZN8ai_state18phoenix_seat_riderEv", "rs_phoenix_seat_rider"],
      ["ai_state::phoenix_boss_load", "_ZN8ai_state17phoenix_boss_loadEv", "rs_phoenix_boss_load"],
      ["phoenix_rider_set_flinch", "_Z24phoenix_rider_set_flinchP9move_info", "rs_phoenix_rider_set_flinch"],
      ["phoenix_set_stage1_anims", "_Z24phoenix_set_stage1_animsP9Character", "rs_phoenix_set_stage1_anims"],
      ["phoenix_setup_anims_wrapper", "_Z27phoenix_setup_anims_wrapperP9Character", "rs_phoenix_setup_anims_wrapper"],
      ["phoenix_setup_anims", "_Z19phoenix_setup_animsP9Character", "rs_phoenix_setup_anims"],
      ["phoenix_unload", "_Z14phoenix_unloadv", "rs_phoenix_unload"],
      ["ai_state::phoenix_ai_idle", "_ZN8ai_state15phoenix_ai_idleEv", "rs_phoenix_ai_idle"],
      ["ai_state::phoenix_choose_attack", "_ZN8ai_state21phoenix_choose_attackEv", "rs_phoenix_choose_attack"],
      ["phoenix_timer_c0_set_random", "_Z27phoenix_timer_c0_set_randomii", "rs_phoenix_timer_c0_set_random"],
      ["phoenix_pick_weighted_move", "_Z26phoenix_pick_weighted_moveP11boss_targetiibb", "rs_phoenix_pick_weighted_move"],
      ["phoenix_threat_find", "_Z19phoenix_threat_findi", "rs_phoenix_threat_find"],
      ["ai_state::phoenix_ai_frame", "_ZN8ai_state16phoenix_ai_frameEv", "rs_phoenix_ai_frame"],
      ["ai_state::phoenix_stage_transition_move", "_ZN8ai_state29phoenix_stage_transition_moveEv", "rs_phoenix_stage_transition_move"],
      ["ai_state::phoenix_check_stage", "_ZN8ai_state19phoenix_check_stageEv", "rs_phoenix_check_stage"],
      ["phoenix_get_attack_range", "_Z24phoenix_get_attack_rangeP9CharacterPf", "rs_phoenix_get_attack_range"],
      ["phoenix_cast_special", "_Z20phoenix_cast_specialP9Characteri", "rs_phoenix_cast_special"],
      ["phoenix_special_strike", "_Z22phoenix_special_strikeP9CharacterS0_", "rs_phoenix_special_strike"],
      ["phoenix_select_ranged_move", "_Z26phoenix_select_ranged_moveP9Character", "rs_phoenix_select_ranged_move"],
      ["phoenix_anim_remap_in", "_Z21phoenix_anim_remap_inP9CharacterPi", "rs_phoenix_anim_remap_in"],
      ["phoenix_anim_remap_out", "_Z22phoenix_anim_remap_outP9CharacterPi", "rs_phoenix_anim_remap_out"],
      ["phoenix_set_foot_anims", "_Z22phoenix_set_foot_animsP9Character", "rs_phoenix_set_foot_anims"],
      ["phoenix_script_hook", "_Z19phoenix_script_hookP9Character", "rs_phoenix_script_hook"],
      ["phoenix_dismount", "_Z16phoenix_dismountP9Character", "rs_phoenix_dismount"],
      ["phoenix_set_ride_anims", "_Z22phoenix_set_ride_animsP9Character", "rs_phoenix_set_ride_anims"],
      ["phoenix_set_solo", "_Z16phoenix_set_soloP9Character", "rs_phoenix_set_solo"],
      ["phoenix_evaluate_target", "_Z23phoenix_evaluate_targetP9CharacterP11boss_target", "rs_phoenix_evaluate_target"],
    ],
  },
  ghost_rider: {
    define: "RUST_GHOST_RIDER_RETIRED",
    units: ["game/unnamed_ghost_rider_0x4b9e70.cpp"], glue: "modern/rust_ghost_rider.cpp", header: "include/engine/rust/ghost_rider_rust.h",
    aliases: [
      ["cmd_ghost_stage", "_Z15cmd_ghost_stagev", "rs_cmd_ghost_stage"],
      ["cmd_ghost_unlink", "_Z16cmd_ghost_unlinkv", "rs_cmd_ghost_unlink"],
      ["cmd_ghost_combat", "_Z16cmd_ghost_combatv", "rs_cmd_ghost_combat"],
      ["ghost_find_rider", "_Z16ghost_find_riderv", "rs_ghost_find_rider"],
      ["cmd_ghost_solo", "_Z14cmd_ghost_solov", "rs_cmd_ghost_solo"],
      ["ghost_find_floor_below", "_Z22ghost_find_floor_belowP9CharacteriP7vector3", "rs_ghost_find_floor_below"],
      ["ai_state::ghost_rider_boss_load", "_ZN8ai_state21ghost_rider_boss_loadEv", "rs_ghost_rider_boss_load"],
      ["ghost_timer_set_random", "_Z22ghost_timer_set_randomii", "rs_ghost_timer_set_random"],
      ["ghost_set_stage1_anims", "_Z22ghost_set_stage1_animsP9Character", "rs_ghost_set_stage1_anims"],
      ["ghost_setup_anims_unmounted", "_Z27ghost_setup_anims_unmountedP9Character", "rs_ghost_setup_anims_unmounted"],
      ["ghost_setup_anims", "_Z17ghost_setup_animsP9Character", "rs_ghost_setup_anims"],
      ["ghost_init_move_ptrs", "_Z20ghost_init_move_ptrsv", "rs_ghost_init_move_ptrs"],
      ["ghost_unload", "_Z12ghost_unloadv", "rs_ghost_unload"],
      ["ghost_script_hook", "_Z17ghost_script_hookP9Character", "rs_ghost_script_hook"],
      ["ai_state::ghost_seat_rider", "_ZN8ai_state16ghost_seat_riderEv", "rs_ghost_seat_rider"],
      ["ai_state::ghost_ai_idle", "_ZN8ai_state13ghost_ai_idleEv", "rs_ghost_ai_idle"],
      ["ai_state::ghost_wander_update", "_ZN8ai_state19ghost_wander_updateEv", "rs_ghost_wander_update"],
      ["ai_state::ghost_wander_start", "_ZN8ai_state18ghost_wander_startEv", "rs_ghost_wander_start"],
      ["ai_state::ghost_choose_attack", "_ZN8ai_state19ghost_choose_attackEv", "rs_ghost_choose_attack"],
      ["ghost_timer2_set_random", "_Z23ghost_timer2_set_randomii", "rs_ghost_timer2_set_random"],
      ["ghost_update_attack_points", "_Z26ghost_update_attack_pointsP9Character", "rs_ghost_update_attack_points"],
      ["ghost_choose_move_target", "_Z24ghost_choose_move_targetP9Character", "rs_ghost_choose_move_target"],
      ["ai_state::ghost_ai_frame", "_ZN8ai_state14ghost_ai_frameEv", "rs_ghost_ai_frame"],
      ["ai_state::ghost_update_stage", "_ZN8ai_state18ghost_update_stageEv", "rs_ghost_update_stage"],
      ["ghost_anim_remap_in", "_Z19ghost_anim_remap_inP9CharacterPi", "rs_ghost_anim_remap_in"],
      ["ghost_anim_remap_out", "_Z20ghost_anim_remap_outP9CharacterPi", "rs_ghost_anim_remap_out"],
      ["ghost_set_foot_anims", "_Z20ghost_set_foot_animsP9Character", "rs_ghost_set_foot_anims"],
      ["ghost_dismount", "_Z14ghost_dismountP9Character", "rs_ghost_dismount"],
      ["ghost_set_ride_anims", "_Z20ghost_set_ride_animsP9Character", "rs_ghost_set_ride_anims"],
      ["ghost_cast_special", "_Z18ghost_cast_specialP9Characteri", "rs_ghost_cast_special"],
      ["ghost_fire_attack", "_Z17ghost_fire_attackP9CharacterS0_", "rs_ghost_fire_attack"],
      ["ghost_target_flags", "_Z18ghost_target_flagsP9CharacterP11boss_target", "rs_ghost_target_flags"],
      ["ghost_is_own_move", "_Z17ghost_is_own_moveP9Character", "rs_ghost_is_own_move"],
      ["ghost_attack_test", "_Z17ghost_attack_testP9Character", "rs_ghost_attack_test"],
      ["ghost_point_in_attack_cone", "_Z26ghost_point_in_attack_coneP9CharacterP11boss_attack", "rs_ghost_point_in_attack_cone"],
      ["ghost_resolve_hit", "_Z17ghost_resolve_hitP9Character", "rs_ghost_resolve_hit"],
      ["ghost_revive_minions", "_Z20ghost_revive_minionsv", "rs_ghost_revive_minions"],
      ["ghost_set_solo", "_Z14ghost_set_soloP9Character", "rs_ghost_set_solo"],
      ["ghost_minions_deactivate", "_Z24ghost_minions_deactivatev", "rs_ghost_minions_deactivate"],
    ],
  },
  file_objects: bodiesOnly("FILE_OBJECTS", ["vsdk/parse.cpp", "vsdk/stringpool.cpp", "vsdk/timestamp.cpp", "vsdk/unnamed_linefile_0x558340.cpp", "vsdk/unnamed_string_0x5566e0.cpp", "vsdk/unnamed_vfile_0x5128b0.cpp"]),   // round 12 (helper_a)
  allocators: bodiesOnly("ALLOCATORS", ["vsdk/memory.cpp", "vsdk/norlsallocpool.cpp"]),   // round 12 (helper_a)
  tables_levels: bodiesOnly("TABLES_LEVELS", ["game/gameplay.cpp", "game/level_scripts.cpp", "game/level_scripts_common.cpp", "game/unnamed_cutscene_0x434900.cpp", "game/unnamed_worldmap_automap_0x42f1e0.cpp"]),
  tables_game: bodiesOnly("TABLES_GAME", ["game/boss_ai.cpp", "game/gamesound.cpp", "game/items.cpp", "game/new_credits.cpp", "game/spells.cpp", "game/unnamed_dialogue_table_0x4feb50.cpp", "game/unnamed_experience_0x489930.cpp", "vsdk/unnamed_snd_0x5204c0.cpp"]),   // round 12 (2026-12-20)
  path_assets: bodiesOnly("PATH_ASSETS", ["game/characterinfo.cpp", "game/pathfinding.cpp", "game/unnamed_cutscene_0x434900.cpp", "game/unnamed_cutscene_script_0x4ed050.cpp", "game/unnamed_icam_0x410760.cpp", "vsdk/character.cpp", "vsdk/effect_mem.cpp", "vsdk/gr_font.cpp", "vsdk/skeleton.cpp"]),   // round 12
  object_life: { ...bodiesOnly("OBJECT_LIFE", ["game/spells.cpp", "game/objects.cpp", "game/characterinfo.cpp", "game/unnamed_fx_0x489c40.cpp", "game/combat.cpp", "vsdk/gr.cpp", "vsdk/unnamed_quaternion_0x5225b0.cpp", "game/unnamed_cutscene_camera_0x493e50.cpp", "game/level_script_lenele2aa.cpp", "game/ai.cpp", "game/conversation.cpp", "game/conversationctl.cpp", "game/unnamed_cutscene_0x434900.cpp", "game/unnamed_decals_0x4bbe80.cpp", "game/unnamed_dialogue_box_0x4d6660.cpp", "game/unnamed_goals_doors_0x475180.cpp", "game/unnamed_projectors_0x4c0250.cpp", "game/unnamed_tentacle_beast_0x4c6480.cpp", "vsdk/character.cpp", "vsdk/character_instance.cpp", "vsdk/matrix.cpp", "vsdk/skeleton.cpp", "vsdk/ui_container.cpp", "vsdk/unnamed_bezier_0x558a30.cpp", "vsdk/unnamed_checkbox_0x553ba0.cpp", "vsdk/unnamed_gadget_0x52bfe0.cpp", "vsdk/unnamed_gr_3d_0x50d9b0.cpp", "vsdk/unnamed_inputbox_0x5521a0.cpp", "vsdk/unnamed_ui_button_0x526940.cpp", "vsdk/unnamed_ui_element_0x542cd0.cpp", "vsdk/unnamed_ui_slider_0x55e040.cpp", "vsdk/unnamed_ui_static_0x527e20.cpp", "vsdk/window.cpp", "vsdk/unnamed_snd_0x5204c0.cpp"]), aliases: OBJECTS_ALIASES.object_life },   // round 12
  // Round 12; since round 15 stage 2 (2026-12-23) its glue goes whole: the public names are aliases, WinMain is Rust's (rewire/main_loop.rs).
  main_loop: {
    ...bodiesOnly("MAIN_LOOP", ["game/summoner.cpp", "game/gameplay.cpp", "vsdk/frametime.cpp", "vsdk/unnamed_exceptionhandler_0x5419a0.cpp"]),
    aliases: [
      ["level_load", "_Z10level_loadv", "rs_main_loop_level_load"],
      ["LoadSettings", "_Z12LoadSettingsv", "rs_main_loop_LoadSettings"],
      ["game_cleanup", "_Z12game_cleanupv", "rs_main_loop_game_cleanup"],
      ["cmd_play_sound", "_Z14cmd_play_soundv", "rs_main_loop_cmd_play_sound"],
      ["cmd_stop_sound", "_Z14cmd_stop_soundv", "rs_main_loop_cmd_stop_sound"],
      ["launch_updater", "_Z14launch_updaterv", "rs_main_loop_launch_updater"],
      ["setup_data_paths", "_Z16setup_data_pathsv", "rs_main_loop_setup_data_paths"],
      ["state_game_frame", "_Z16state_game_framev", "rs_main_loop_state_game_frame"],
      ["game_render_frame", "_Z17game_render_framev", "rs_main_loop_game_render_frame"],
      ["summoner_cfg_load", "_Z17summoner_cfg_loadv", "rs_main_loop_summoner_cfg_load"],
      ["summoner_cfg_save", "_Z17summoner_cfg_savev", "rs_main_loop_summoner_cfg_save"],
      ["console_sound_stop", "_Z18console_sound_stopv", "rs_main_loop_console_sound_stop"],
      ["RecordExceptionInfo", "_Z19RecordExceptionInfoP19_EXCEPTION_POINTERSPKc", "rs_main_loop_RecordExceptionInfo"],
      ["cmdline_read_params", "_Z19cmdline_read_paramsv", "rs_main_loop_cmdline_read_params"],
      ["game_shutdown_systems", "_Z21game_shutdown_systemsv", "rs_main_loop_game_shutdown_systems"],
      ["mem_time_frametime_wait_us", "_Z26mem_time_frametime_wait_usi", "rs_main_loop_mem_time_frametime_wait_us"],
      ["GameInit", "_Z8GameInitv", "rs_main_loop_GameInit"],
      ["MainLoop", "_Z8MainLoopv", "rs_main_loop_MainLoop"],
      ["cmd_gamma", "_Z9cmd_gammav", "rs_main_loop_cmd_gamma"],
    ],
  },
  console_saves: { ...bodiesOnly("CONSOLE_SAVES", ["vsdk/console.cpp", "game/ai.cpp", "game/combat.cpp", "game/characterinfo.cpp", "game/level_scripts.cpp", "game/pathfinding.cpp", "game/unnamed_ai_move_0x4b1410.cpp", "game/unnamed_camera_0x4778b0.cpp", "game/unnamed_cutscene_0x434900.cpp", "vsdk/character_instance.cpp", "vsdk/unnamed_gr_3d_0x50d9b0.cpp", "vsdk/unnamed_movement_0x531d20.cpp", "vsdk/cmdline.cpp", "game/new_saveload.cpp", "game/unnamed_worldmap_automap_0x42f1e0.cpp", "vsdk/unnamed_os_0x530b90.cpp"]), aliases: screenAliases.console_saves },   // round 12
  editor_files: { ...bodiesOnly("EDITOR_FILES", ["game/unnamed_script_editor_0x4de0b0.cpp", "game/unnamed_editor_dialogs_0x430bc0.cpp"]), aliases: screenAliases.editor_files },   // round 13 (editor_files)
  editor_windows: { ...bodiesOnly("EDITOR_WINDOWS", ["game/unnamed_script_editor_0x4de0b0.cpp"]), aliases: screenAliases.editor_windows },   // round 13 (editor_windows)
  // Round 14 stage 1 (2026-12-22, helper_a): the instruments' C++ writers. Each lane puts its C++ writer under #ifndef RUST_<NAME>_RETIRED
  // when it says the writer can leave the rehearsal exe; until then retiring it changes nothing.
  traces_a: { ...bodiesOnly("TRACES_A", ["modern/screen_trace.cpp", "modern/gr_trace.cpp", "modern/pix_trace.cpp"]) },
  table_image: { ...bodiesOnly("TABLE_IMAGE", ["modern/table_image.cpp"]) },
  // Round 14 stage 2 (2026-12-22, helper): the host parts (rust-build.mjs HOST_PARTS). Each lane puts its C++ (the cpp_* functions) under
  // #ifndef RUST_HOST_<PART>_RETIRED; the row's cargo feature retired_host_<part> makes its Rust call no cpp_* (notes/host-cnames.md rule 5).
  // host_jpeg also leaves libjpeg's objects out of the link (the Rust then defines the eight entry points gr.cpp calls).
  // (The units stay compiled where a lane keeps other C++ in them: ds_shims.cpp's recorder and writer, gl_shims.cpp's, gr_opengl.cpp's back end.)
  host_ds: { ...bodiesOnly("HOST_DS", ["modern/ds_shims.cpp"]), glue: "modern/ds_shims.cpp" },
  host_gl: { ...bodiesOnly("HOST_GL", ["modern/gl_shims.cpp", "vsdk/gr_opengl.cpp"]), glue: "modern/gl_shims.cpp" },
  host_display: { ...bodiesOnly("HOST_DISPLAY", ["modern/display.cpp", "modern/gamma.cpp", "modern/host.cpp"]), glue: "modern/rust_host_display.cpp" },
  host_keys: { ...bodiesOnly("HOST_KEYS", ["modern/keys.cpp", "experimental/controller.cpp"]), glue: "modern/rust_host_keys.cpp" },
  host_movies: { ...bodiesOnly("HOST_MOVIES", ["modern/bink.cpp", "vsdk/unnamed_movie_0x5172f0.cpp"]), glue: "modern/rust_movies.cpp" },
  host_vk_device: { vk: true, ...bodiesOnly("HOST_VK_DEVICE", ["modern/vk_device.cpp", "modern/vk_post.cpp"]), glue: "modern/rust_host_vk_device.cpp" },
  host_vk_draw: { vk: true, ...bodiesOnly("HOST_VK_DRAW", ["modern/vk_dispatch.cpp", "modern/vk_draw.cpp", "modern/vk_tcache.cpp", "modern/vk_scene_level.cpp", "modern/vk_scene_mesh.cpp"]), glue: "modern/rust_host_vk_draw.cpp" },
  host_features: { ...bodiesOnly("HOST_FEATURES", ["experimental/autosave.cpp", "experimental/cheats.cpp", "experimental/display.cpp", "experimental/exp_config.cpp", "experimental/exp_hooks.cpp", "experimental/gameopts.cpp", "experimental/hires.cpp", "experimental/levelreverb.cpp", "experimental/widescreen.cpp"]), glue: "modern/rust_features.cpp" },   // its cargo feature guards nothing in the lane's own code (the glue hands the Rust the cpp_* table, NULL when retired)
  host_jpeg: { ...bodiesOnly("HOST_JPEG", []), glue: "modern/rust_host_jpeg.cpp" },
  editor_world: { ...bodiesOnly("EDITOR_WORLD", ["game/unnamed_script_editor_0x4de0b0.cpp", "game/unnamed_cutscene_script_0x4ed050.cpp", "vsdk/unnamed_gr_line_0x53e520.cpp", "vsdk/unnamed_ix_0x53ac20.cpp", "vsdk/unnamed_sound_emitter_0x546150.cpp", "vsdk/unnamed_ui_button_0x526940.cpp", "vsdk/unnamed_ui_manager_0x52f570.cpp", "vsdk/window.cpp"]), aliases: screenAliases.editor_world },   // round 13 (2026-12-21)
  // Round 15 stage 1, retire_c (2026-12-23, src/rust/notes/retire.md): the level script groups, effects, textures, OpenGL and sound.
  // sound_lib's cargo feature makes the crate's own snd_load (rs_sound_lib_snd_load) the one the Rust calls; the harness's hooks read both features.
  ls_iona: bodiesOnly("LS_IONA", ["game/level_script_catacombs.cpp", "game/level_script_ikaemosbottomint.cpp", "game/level_script_ikaemosext.cpp", "game/level_script_ikaemosext2.cpp", "game/level_script_ikaemosl2.cpp", "game/level_script_ikaemosu.cpp", "game/level_script_iona_ext2.cpp", "game/level_script_ionaext.cpp", "game/level_script_sewers.cpp"]),
  ls_lenele: bodiesOnly("LS_LENELE", ["game/level_script_courtyard.cpp", "game/level_script_eleh.cpp", "game/level_script_lenele1aa.cpp", "game/level_script_lenele1ab.cpp", "game/level_script_lenele2aa.cpp", "game/level_script_lenele2ab.cpp", "game/level_script_lenele2d.cpp", "game/level_script_lenele3a.cpp", "game/level_script_lenele3d.cpp", "game/level_script_masad.cpp", "game/level_script_slums.cpp", "game/level_script_tancredhouse.cpp", "game/level_script_test.cpp"]),
  ls_temples: bodiesOnly("LS_TEMPLES", ["game/level_script_lpalaceint.cpp", "game/level_script_lpalaceint02.cpp", "game/level_script_temple_inside.cpp", "game/level_script_templeint2.cpp"]),
  ls_wolong: bodiesOnly("LS_WOLONG", ["game/level_script_jadetemple.cpp", "game/level_script_liangshan.cpp", "game/level_script_wolong.cpp", "game/level_script_wolong2.cpp", "game/level_script_wolong_caverns.cpp"]),
  ls_world: bodiesOnly("LS_WORLD", ["game/level_script_khosanilab2.cpp", "game/level_script_khosanistrng.cpp", "game/level_script_rand_desert.cpp", "game/level_script_rand_forest01.cpp", "game/level_script_rand_forestnite1.cpp", "game/level_script_rand_hills01.cpp", "game/level_script_worldmap.cpp"]),
  vfx: { ...bodiesOnly("VFX", ["vsdk/unnamed_vfx_0x536950.cpp", "vsdk/unnamed_vfx_emitter_0x55ff00.cpp", "vsdk/unnamed_vfx_mesh_0x562a30.cpp"]), aliases: [
    ["vfx_instance::init_nodes", "_ZN12vfx_instance10init_nodesEP8vfx_basebb", "rs_vfx_init_nodes"],
    ["vfx_instance::process", "_ZN12vfx_instance7processEfPK7vector3PK6matrix", "rs_vfx_process"],
    ["vfx_instance::get_node_world_transform", "_ZN12vfx_instance24get_node_world_transformEi7vector36matrixiib", "rs_vfx_get_node_world_transform"],
    ["cmd_dump_mesh_frames", "_Z20cmd_dump_mesh_framesv", "rs_vfx_cmd_dump_mesh_frames"],
  ] },
  bitmaps: { ...bodiesOnly("BITMAPS", ["vsdk/bmpman.cpp", "vsdk/targautils.cpp", "vsdk/unnamed_jpeg_write_0x5565e0.cpp"]), aliases: [
    ["cmd_load_mipmaps", "_Z16cmd_load_mipmapsv", "rs_bitmaps_cmd_load_mipmaps"],
    ["cmd_change_texture_res", "_Z22cmd_change_texture_resv", "rs_bitmaps_cmd_change_texture_res"],
    ["bm_handle_to_index", "_Z18bm_handle_to_indexi", "rs_bitmaps_handle_to_index"],
    ["bm_get_current_frame", "_Z20bm_get_current_framei", "rs_bitmaps_get_current_frame"],
    ["bm_load", "_Z7bm_loadPKcii", "rs_bitmaps_load"],
    ["bm_reload", "_Z9bm_reloadi", "rs_bitmaps_reload"],
    ["bm_replace_file", "_Z15bm_replace_fileiPKci", "rs_bitmaps_replace_file"],
    ["bm_get_dimensions", "_Z17bm_get_dimensionsiPiS_", "rs_bitmaps_get_dimensions"],
    ["bm_get_mipmap_info", "_Z18bm_get_mipmap_infoiPiS_S_S_", "rs_bitmaps_get_mipmap_info"],
    ["bm_has_alpha", "_Z12bm_has_alphai", "rs_bitmaps_has_alpha"],
    ["bm_get_data", "_Z11bm_get_dataiPPvS0_", "rs_bitmaps_get_data"],
    ["bm_unlock", "_Z9bm_unlocki", "rs_bitmaps_unlock"],
    ["bm_get_filename", "_Z15bm_get_filenamei", "rs_bitmaps_get_filename"],
    ["bm_release", "_Z10bm_releasei", "rs_bitmaps_release"],
    ["bm_create", "_Z9bm_createiiiPvS_i", "rs_bitmaps_create"],
  ] },
  gl_backend: { ...bodiesOnly("GL_BACKEND", ["vsdk/gr_opengl.cpp"]), aliases: [
    ["gr_opengl_tcache_close_gl", "_Z25gr_opengl_tcache_close_glv", "rs_gl_backend_tcache_close"],
    ["gr_opengl_texture_init_gl", "_Z25gr_opengl_texture_init_glv", "rs_gl_backend_texture_init"],
    ["gr_opengl_tcache_flush_gl", "_Z25gr_opengl_tcache_flush_glv", "rs_gl_backend_tcache_flush"],
    ["gr_opengl_tcache_frame_gl", "_Z25gr_opengl_tcache_frame_glv", "rs_gl_backend_tcache_frame"],
    ["gr_opengl_tcache_set_gl", "_Z23gr_opengl_tcache_set_gliPfS_i", "rs_gl_backend_tcache_set"],
    ["gr_opengl_mark_texture_dirty_gl", "_Z31gr_opengl_mark_texture_dirty_gli", "rs_gl_backend_mark_texture_dirty"],
    ["gr_opengl_tcache_free_gl", "_Z24gr_opengl_tcache_free_gli", "rs_gl_backend_tcache_free"],
    ["gr_opengl_get_current_mode_gl", "_Z29gr_opengl_get_current_mode_glv", "rs_gl_backend_get_current_mode"],
    ["gr_opengl_set_mode_gl", "_Z21gr_opengl_set_mode_glN2gr4ModeE", "rs_gl_backend_set_mode"],
    ["gr_opengl_page_in_gl", "_Z20gr_opengl_page_in_glii", "rs_gl_backend_page_in"],
    ["gr_opengl_set_bitmap_gl", "_Z23gr_opengl_set_bitmap_glN2gr4ModeEii", "rs_gl_backend_set_bitmap"],
    ["gr_opengl_close_gl", "_Z18gr_opengl_close_glv", "rs_gl_backend_close"],
    ["gr_opengl_flip_gl", "_Z17gr_opengl_flip_glv", "rs_gl_backend_flip"],
    ["gr_opengl_clear_gl", "_Z18gr_opengl_clear_glv", "rs_gl_backend_clear"],
    ["gr_opengl_zbuffer_clear_gl", "_Z26gr_opengl_zbuffer_clear_glv", "rs_gl_backend_zbuffer_clear"],
    ["gr_opengl_set_viewport_gl", "_Z25gr_opengl_set_viewport_glv", "rs_gl_backend_set_viewport"],
    ["gr_opengl_apply_tint_gl", "_Z23gr_opengl_apply_tint_glPh", "rs_gl_backend_apply_tint"],
    ["gr_opengl_bitmap_gl", "_Z19gr_opengl_bitmap_gliiiiiiiiiN2gr4ModeE", "rs_gl_backend_bitmap"],
    ["gr_opengl_set_color_gl", "_Z22gr_opengl_set_color_glv", "rs_gl_backend_set_color"],
    ["gr_opengl_line_gl", "_Z17gr_opengl_line_glffffN2gr4ModeE", "rs_gl_backend_line"],
    ["gr_opengl_line_3d_gl", "_Z20gr_opengl_line_3d_glP9gr_vertexS0_N2gr4ModeE", "rs_gl_backend_line_3d"],
    ["gr_opengl_tmapper_gl", "_Z20gr_opengl_tmapper_gliPP9gr_vertexN2gr4ModeE", "rs_gl_backend_tmapper"],
    ["gr_opengl_read_backbuffer_gl", "_Z28gr_opengl_read_backbuffer_gliiiiPh", "rs_gl_backend_read_backbuffer"],
    ["gr_opengl_set_fog_gl", "_Z20gr_opengl_set_fog_gli", "rs_gl_backend_set_fog"],
    ["gr_opengl_set_antialias_gl", "_Z26gr_opengl_set_antialias_glb", "rs_gl_backend_set_antialias"],
  ] },
  ds_layer: bodiesOnly("DS_LAYER", ["vsdk/unnamed_ds_0x55bf90.cpp", "vsdk/unnamed_ds3d_0x55ddb0.cpp"]),
  sndstream: bodiesOnly("SNDSTREAM", ["vsdk/unnamed_sndstream_0x566560.cpp"]),
  sound_lib: bodiesOnly("SOUND_LIB", ["vsdk/unnamed_snd_0x5204c0.cpp", "vsdk/unnamed_eax_0x521e40.cpp"]),
  game_sound: bodiesOnly("GAME_SOUND", ["game/gamesound.cpp", "vsdk/unnamed_sound_emitter_0x546150.cpp"]),
  // Round 15 stage 1, retire_a (2026-12-23; src/rust/notes/retire.md, "Round 15, retire_a").
  ai: { ...bodiesOnly("AI", ["game/ai.cpp"]), aliases: aliasFile("ai") },
  ai_move: { ...bodiesOnly("AI_MOVE", ["game/unnamed_ai_move_0x4b1410.cpp"]), aliases: aliasFile("ai_move") },
  boss_ai: { ...bodiesOnly("BOSS_AI", ["game/boss_ai.cpp"]), aliases: aliasFile("boss_ai") },
  objects: { ...bodiesOnly("OBJECTS", ["game/objects.cpp"]), aliases: OBJECTS_ALIASES.objects },
  game_misc: { ...bodiesOnly("GAME_MISC", ["game/unnamed_containers_0x489730.cpp", "game/unnamed_cutscene_script_0x4ed050.cpp", "game/unnamed_effectstream_0x440400.cpp", "game/unnamed_gameseq_0x401000.cpp", "game/unnamed_handleslots_0x4a3640.cpp", "game/unnamed_level_complete_0x4b0960.cpp", "game/unnamed_lobj_raycast_0x4ae890.cpp", "game/unnamed_rand_levels_0x4ee840.cpp"]), aliases: aliasFile("game_misc") },
  ca_mesh: { ...bodiesOnly("CA_MESH", ["vsdk/unnamed_ca_mesh_0x50af80.cpp"]), aliases: [
    ["gr_opengl_render_character_mesh_gl", "_Z34gr_opengl_render_character_mesh_glP3vimP7vector3P6matrixP13gr_light_desciiii", "rs_ca_mesh_opengl_render"],
  ] },
  levelrender: { ...bodiesOnly("LEVELRENDER", ["game/levelrender.cpp"]), aliases: [
    ["cmd_time_mult", "_Z13cmd_time_multv", "rs_levelrender_cmd_time_mult"],
    ["cmd_space_mult", "_Z14cmd_space_multv", "rs_levelrender_cmd_space_mult"],
    ["cmd_small_mesh_threshold", "_Z24cmd_small_mesh_thresholdv", "rs_levelrender_cmd_small_mesh_threshold"],
    ["levelrender_draw_list_opengl_gl", "_Z31levelrender_draw_list_opengl_glP4lobjijPP14attached_light", "rs_levelrender_draw_list_opengl"],
  ] },   // the Direct3D and Glide draw lists stay in the unit; gr_stub takes them out
  camera: { ...bodiesOnly("CAMERA", ["game/unnamed_camera_0x4778b0.cpp"]), aliases: CHARACTER_ALIASES.camera },
  char_harm: { ...bodiesOnly("CHAR_HARM", ["game/living_entity.cpp"]), aliases: CHARACTER_ALIASES.char_harm },
  char_motion: { ...bodiesOnly("CHAR_MOTION", ["game/living_entity.cpp"]), aliases: CHARACTER_ALIASES.char_motion },
  char_records: { ...bodiesOnly("CHAR_RECORDS", ["game/living_entity.cpp"]), aliases: CHARACTER_ALIASES.char_records },
  characters: { ...bodiesOnly("CHARACTERS", ["game/living_entity.cpp"]), aliases: OBJECTS_ALIASES.characters },
  // Round 15 stage 1 (2026-12-23, retire_b): rows of 2026-12-19's "what holds the others" whose blocks are placed by hand (retire.md, round 15).
  pfgeom: { ...bodiesOnly("PFGEOM", ["game/unnamed_pfgeom_0x4a4ee0.cpp"]), aliases: aliasFile("pfgeom") },
  registry: bodiesOnly("REGISTRY", ["modern/registry.cpp"]),
  localize: bodiesOnly("LOCALIZE", ["vsdk/unnamed_localize_0x503f60.cpp"]),
  vecquat: { ...bodiesOnly("VECQUAT", ["vsdk/unnamed_quaternion_0x5225b0.cpp", "vsdk/unnamed_vector_0x523f30.cpp"]), aliases: [
    ["vector3::normalize", "_ZN7vector39normalizeEv", "rs_vq_v3_normalize"],
    ["vector3::rotate", "_ZN7vector36rotateERK6matrix", "rs_vq_v3_rotate"],
    ["vector3::zero", "_ZN7vector34zeroEv", "rs_vq_v3_zero"],
    ["vector3_perp", "_Z12vector3_perpP7vector3PKS_S2_S2_", "rs_vq_perp"],
    ["quaternion::to_matrix_b", "_ZNK10quaternion11to_matrix_bEP6matrix", "rs_vq_q_to_matrix_b"],
    ["quaternion::make_identity", "_ZN10quaternion13make_identityEv", "rs_vq_q_make_identity"],
  ] },
  mem_time: bodiesOnly("MEM_TIME", ["vsdk/debug.cpp", "vsdk/frametime.cpp", "vsdk/timer.cpp", "vsdk/timestamp.cpp", "vsdk/unnamed_debug_stubs_0x531c10.cpp"]),
  engine_misc: bodiesOnly("ENGINE_MISC", ["vsdk/console.cpp", "vsdk/unnamed_anim_track_0x550660.cpp", "vsdk/unnamed_bezier_0x558a30.cpp", "vsdk/unnamed_bitarray_0x55bd80.cpp", "vsdk/unnamed_floatmath_0x542500.cpp", "vsdk/unnamed_ix_0x53ac20.cpp", "vsdk/unnamed_lfsr_0x559db0.cpp", "vsdk/unnamed_movement_0x531d20.cpp", "vsdk/unnamed_perlin_0x546d00.cpp", "vsdk/unnamed_vif_0x5329f0.cpp"]),
  input_os: bodiesOnly("INPUT_OS", ["game/unnamed_input_0x4343a0.cpp", "vsdk/unnamed_key_0x5093a0.cpp", "vsdk/unnamed_mouse_0x500a30.cpp", "vsdk/unnamed_os_0x530b90.cpp"]),
  ui_gadget: { ...bodiesOnly("UI_GADGET", ["vsdk/unnamed_gadget_0x52bfe0.cpp", "vsdk/unnamed_progress_0x503dd0.cpp", "vsdk/unnamed_ui_button_0x526940.cpp", "vsdk/unnamed_ui_static_0x527e20.cpp"]), aliases: OBJECTS_ALIASES.ui_gadget },
  ui_window: { ...bodiesOnly("UI_WINDOW", ["game/new_pickup.cpp", "vsdk/window.cpp"]), aliases: OBJECTS_ALIASES.ui_window },
  vfile: bodiesOnly("VFILE", ["vsdk/unnamed_vfile_0x5128b0.cpp", "vsdk/unnamed_vfile_array_0x544e50.cpp", "vsdk/unnamed_vfile_rw_0x525720.cpp"]),
  parse_strings: bodiesOnly("PARSE_STRINGS", ["vsdk/parse.cpp", "vsdk/plainstring.cpp", "vsdk/unnamed_string_0x5566e0.cpp"]),
  // ---- round 15, harness (2026-12-23, src/rust/notes/harness_r15.md): the harness and the last three instruments. Each compiles its C++
  // out whole and has a cargo feature. ds_trace needs host_ds in the list, gl_trace host_gl (an #error says so): the C++ hosts write
  // their lines through those files. The check-mode recorders of ds_shims.cpp and gl_shims.cpp go with them.
  harness: { ...bodiesOnly("HARNESS", ["modern/agent.cpp", "modern/repro.cpp", "modern/host_trace.cpp"]) },
  traces_b: { ...bodiesOnly("TRACES_B", ["modern/sound_trace.cpp", "modern/file_trace.cpp", "modern/globals_image.cpp", "modern/startup_lists.cpp", "experimental/repro.cpp"]) },
  ds_trace: { ...bodiesOnly("DS_TRACE", ["modern/ds_shims.cpp"]), glue: "modern/ds_shims.cpp" },
  gl_trace: { ...bodiesOnly("GL_TRACE", ["modern/gl_shims.cpp"]), glue: "modern/rust_gl_trace.cpp" },
  // Round 15 stage 1 (2026-12-23, mp_shared; src/rust/notes/mp_shared.md): the multiplayer units compile to nothing (the Rust module
  // mp_stub gives the names left; this also takes out mp_shared's reference bodies, so mp_shared has no row of its own), and the
  // Direct3D and Glide back ends with the two draw lists (gr_stub).
  mp_stub: { ...bodiesOnly("MP_STUB", ["game/multi_chattracker.cpp", "game/multi_door.cpp", "game/multichat.cpp", "game/multicontainer.cpp", "game/multiendgame.cpp", "game/multiplayerdata.cpp", "game/multisave.cpp", "game/multispell.cpp", "game/multitrade.cpp", "game/new_charselect.cpp", "game/new_gamecreate.cpp", "game/new_gamelist.cpp", "game/new_int_multi_update.cpp", "game/new_itemtrade.cpp", "game/new_levelselect.cpp", "game/new_multi.cpp", "game/new_multichat.cpp", "game/new_pxo_banner.cpp", "game/new_pxochat.cpp", "game/unnamed_equip_packets_0x4878a0.cpp", "game/unnamed_gamelist_0x4705b0.cpp", "game/unnamed_gtrack_0x4ae330.cpp", "game/unnamed_kick_0x471df0.cpp", "game/unnamed_lobby_0x43ef30.cpp", "game/unnamed_mlayout_0x43f9d0.cpp", "game/unnamed_mp_join_0x4ab0f0.cpp", "game/unnamed_mp_objects_0x47f860.cpp", "game/unnamed_mpmenus_0x43eb00.cpp", "game/unnamed_netpackets_0x441820.cpp", "game/unnamed_netsession_0x440b40.cpp", "game/unnamed_swi_0x488230.cpp", "game/unnamed_utrack_0x48d7c0.cpp", "vsdk/unnamed_ftp_0x559ea0.cpp", "vsdk/unnamed_http_0x55a8e0.cpp", "vsdk/unnamed_inetgetfile_0x51b760.cpp", "vsdk/unnamed_net_0x517590.cpp"]), glue: "modern/rust_mp_shared.cpp", aliases: OBJECTS_ALIASES.mp_stub },
  gr_stub: { ...bodiesOnly("GR_STUB", ["vsdk/gr_direct3d.cpp", "vsdk/gr_glide.cpp", "vsdk/unnamed_d3d_tcache_0x54bb30.cpp", "game/levelrender.cpp"]), glue: "modern/rust_gr2d.cpp" },
  // Round 15 stage 2 (2026-12-23, s2_startdata; src/rust/notes/startup.md and data-move.md, "The retired build"). startup: no C++ initialiser
  // slot; WinMain's Rust runs the ordered list (startup/order.rs), so it needs main_loop's row and the data groups (checked below).
  // data: the game units' last C++ data objects and src/link/x64_stubs.c (retired_data.rs).
  startup: bodiesOnly("STARTUP", []),
  data: { ...bodiesOnly("DATA", ["game/gamesound.cpp", "game/new_credits.cpp", "game/unnamed_dialogue_table_0x4feb50.cpp", "game/unnamed_lamp_glow_0x4c0a40.cpp"]), glue: null },
};
// Round 15 stage 2 (s2_system): the names of its modules that other C++ and the .addr table still ask for.
for (const [m, rows] of Object.entries(systemAliases)) RETIRE[m].aliases = [...RETIRE[m].aliases, ...rows];
// Round 15 (2026-12-23, rewire): `--retire all` = every module that has a row (without VULKAN_SDK the Vulkan rows are left out); `-NAME` in
// the list takes a module out again (`--retire all,-hud`, for bisecting a retired build).
const retireAsked = String(opt("--retire", "")).split(",").map((m) => m.trim()).filter(Boolean), retireAll = retireAsked.includes("all");
const retireWithout = retireAsked.filter((m) => m.startsWith("-")).map((m) => m.slice(1));
const retireVk = !!process.env.VULKAN_SDK && existsSync(join(process.env.VULKAN_SDK, "Include", "vulkan", "vulkan.h"));
const retireNames = [...new Set(retireAsked.filter((m) => !m.startsWith("-")).flatMap((m) => m === "all" ? Object.keys(RETIRE).filter((k) => !RETIRE[k].vk || retireVk) : [m]))].filter((m) => !retireWithout.includes(m));
{ const bad = retireWithout.filter((m) => !RETIRE[m]); if (bad.length) { console.error(`--retire: unknown module -${bad.join(", -")}`); process.exit(2); } }
const retireUnknown = retireNames.filter((m) => !RETIRE[m]);
if (args.includes("--retire") && !retireNames.length || retireUnknown.length) { console.error(`--retire: unknown module ${retireUnknown.join(", ") || "(none given)"} (${Object.keys(RETIRE).join(", ")})`); process.exit(2); }
// Round 15 stage 2 (2026-12-23): the rows of tools/retire-aliases.tsv, for modules whose whole glue file leaves the retired build.
for (const l of readFileSync(join(repo, "tools", "retire-aliases.tsv"), "utf8").split(/\r?\n/)) {
  const [m, q, sym, rs] = l.split("\t");
  if (rs && RETIRE[m]) RETIRE[m].aliases.push([q, sym, rs]);
}
const retires = retireNames.map((m) => RETIRE[m]), retire = retires.length > 0, retireAliases = retires.flatMap((r) => r.aliases);
if (retire && flag("--rust-check")) { console.error("--retire cannot go with --rust-check (the retired module has no C++ to compare)"); process.exit(2); }
const rustCheck = flag("--rust-check"), rust = rustCheck || flag("--rust") || !!retire;
if (rust && !x64) { console.error("--rust / --rust-check need --compiler clang --arch x64 (the Rust port is 64-bit only)"); process.exit(2); }
// Round 1 of the parallel port (2026-12-13): one define pair per module slot; each module's files are its own.
const RUST_MODULES = ["PFGEOM", "PATHFINDING", "COMBAT", "GHOST_RIDER", "CAMERA", "MATRIX", "KHOSANI_LAB", "LOCALIZE", "PARTY_INVENTORY", "AI_THINK", "GAMETARGET", "PHOENIX", "AI", "AI_COMBAT", "AI_MOVE", "BOSS_AI", "SERPENT", "TIGER", "SMALL_BOSSES", "PLAYER", "ITEMS", "VECQUAT", "CHARACTER_INSTANCE", "OBJECTS", "AI_GROUPS", "CHARACTERS", "AVOIDANCE", "GOALS_DOORS", "SPELLS", "GAMEPLAY", "PYRUL_MACHIVAL", "LATE_BOSSES", "TENTACLE", "EVIL_JOSEPH", "SKELETON", "CUTSCENE", "CHARACTERINFO", "VISIBILITY_STATES", "CONVERSATION", "FX", "EFFECT_MEM", "VFX", "PARSE_STRINGS", "CA_MESH", "MAINMENU", "REGISTRY", "LS_CORE", "LS_COMMON", "LS_LENELE", "LS_WORLD", "LS_IONA", "LS_WOLONG", "LS_TEMPLES", "HARNESS", "UI_SCREENS", "GAME_MISC", "ENGINE_MISC", "VFILE", "FILES", "MEM_TIME", "INPUT_OS", "UI_GADGET", "UI_WIDGETS", "UI_WINDOW", "UI_CORE", "HUD", "DIALOGUE", "INVENTORY", "SHOPS", "STATUS", "SKILL_SPELL", "SAVELOAD", "OPTIONS", "AUTOMAP", "SIDE_SCREENS", "SOUND_LIB", "DS_LAYER", "SNDSTREAM", "GAME_SOUND", "RENDER_SCENE", "SCENE_EFFECTS", "LEVEL_LOAD", "LIGHTS", "GR3D", "GR2D", "VFX_LINES", "GL_BACKEND", "BITMAPS", "LEVELRENDER", "CHAR_HARM", "CHAR_MOTION", "CHAR_RECORDS", "ALLOCATORS", "FILE_OBJECTS", "TABLES_GAME", "TABLES_LEVELS", "PATH_ASSETS", "OBJECT_LIFE", "MAIN_LOOP", "CONSOLE_SAVES", "LISTBOX", "EDITOR_FILES", "EDITOR_WINDOWS", "EDITOR_WORLD", "MP_SHARED"];  // round 2: 2026-12-13; round 3: 2026-12-14; round 4 and 5: 2026-12-15; round 6: 2026-12-16; round 7: 2026-12-16; round 8: 2026-12-17; round 9: 2026-12-17; round 10: 2026-12-18; round 11: 2026-12-19; round 12: 2026-12-20; round 13: 2026-12-21
if (rust) defines.push(...RUST_MODULES.map((m) => "RUST_" + m), ...(rustCheck ? RUST_MODULES.map((m) => "RUST_" + m + "_CHECK") : []));
// Round 14 stage 1 (2026-12-22, src/rust/notes/round14-plan.md): the instruments (trace and image writers) in Rust, one define
// RUST_<NAME> for the C++ side and one cargo feature for the Rust side each (rust-build.mjs INSTRUMENTS), on with --rust, --rust-check
// and --retire; no _CHECK: [Debug] RustTraces=2 runs both writers. RUST_HOST (step 0 item 1): [Debug] RustHost defaults to 1 (nothing
// behind it until stage 2).
if (rust) defines.push(...INSTRUMENTS.map(([d]) => "RUST_" + d), "RUST_HOST");
// Round 14 stage 2 (2026-12-22): the host parts, RUST_HOST_<PART> and its cargo feature, on with --rust, --rust-check and --retire
// (rust-build.mjs HOST_PARTS); [Debug] RustHost=0|1 picks the side at run time in one exe.
// The Vulkan parts only with the Vulkan SDK (vkHere: the same test as vulkanSdk below, which comes later in this file).
const vkHere = !!(x64 && process.env.VULKAN_SDK && existsSync(join(process.env.VULKAN_SDK, "Include", "vulkan", "vulkan.h")));
const hostParts = HOST_PARTS.filter(([, , , vk]) => !vk || vkHere);
if (rust) defines.push(...hostParts.map(([d]) => "RUST_" + d));
if (retireNames.some((m) => RETIRE[m].vk) && !vkHere) { console.error("--retire host_vk_*: needs VULKAN_SDK (the Vulkan host parts)"); process.exit(2); }
if (retire) defines.push(...retires.map((r) => r.define));
// Round 12's pilots (2026-12-20, src/rust/notes/pilots-r12.md). Cargo never sees the C++ defines, so the Rust side of each pilot is a
// cargo feature: data_pilot only for --define RUST_DATA_PILOT (not set by --rust: the slot is not in RUST_MODULES), and
// retired_ls_common only when --retire lists ls_common (since round 15 every retired module has one). A normal --rust build passes no feature and links the same library as before.
const dataPilot = defines.includes("RUST_DATA_PILOT");
if (dataPilot && !rust) { console.error("--define RUST_DATA_PILOT needs --rust (or --retire)"); process.exit(2); }
// --data LIST (round 13, 2026-12-21, src/rust/notes/data-move.md): the C++ data objects of the listed unit groups come from Rust
// (tools/data-groups.mjs; "first_auto,ui_hand", "auto" = every group's AUTO, "all"). Each switch is a define for the C++ guards
// (RUST_DATA_<GROUP>_AUTO / _HAND) and a cargo feature (data_<group>_auto / _hand). Works with --rust, --rust-check and --retire; own
// output folder and exe name, and cargo's own target folder per feature set, so no other build changes.
// Since round 13's all-data step (2026-12-21): with no --data, --rust, --rust-check and --retire turn every group on (dataDefault); `--data none`
// turns them all off (the builds of rounds 1 to 12, output -data-none). --data-ref and --define RUST_DATA_PILOT keep every group off.
const dataRef = flag("--data-ref");
const dataNone = flag("--data") && String(opt("--data")).trim().toLowerCase() === "none";
const dataDefault = rust && !flag("--data") && !dataRef && !dataPilot;
let dataSwitches = [];
if (flag("--data")) {
  if (!rust) { console.error("--data needs --rust, --rust-check or --retire"); process.exit(2); }
  if (!dataNone) try { const added = []; dataSwitches = parseData(opt("--data"), added); if (added.length) console.log(`--data: ${added.join(", ")} added (a group's HAND needs its AUTO)`); } catch (e) { console.error("--data: " + e.message); process.exit(2); }
} else if (dataDefault) dataSwitches = [...SWITCHES];
defines.push(...dataSwitches.map((s) => "RUST_DATA_" + s.toUpperCase()));
if (args.some((a, i) => args[i - 1] === "--define" && /^RUST_DATA_\w+_(AUTO|HAND)$/.test(a))) { console.error("use --data, not --define RUST_DATA_*: the Rust side needs its cargo feature"); process.exit(2); }
const dataHash = (l) => createHash("sha1").update(l.join(",")).digest("hex").slice(0, 6);
const dataAuto = SWITCHES.filter((s) => s.endsWith("_auto"));
const dataTag = dataDefault ? "" : dataNone ? "-data-none" : !dataSwitches.length ? "" : dataSwitches.length === SWITCHES.length ? "-data-all" : dataSwitches.join() === dataAuto.join() ? "-data-auto"
  : dataSwitches.length <= 3 ? "-data-" + dataSwitches.join("-") : `-data-${dataSwitches.length}groups-${dataHash(dataSwitches)}`;
// --data-ref: the reference objects tools/data-to-rust.mjs and tools/data-check.mjs read: the units of a --rust build with every data
// group off, compiled with -fdata-sections (one section per object, so its size and alignment are exact)
// and -fstandalone-debug (every type described in every object). Nothing is linked.
if ((retireNames.includes("startup") || retireNames.includes("data")) && !dataDefault) { console.error("--retire startup and --retire data need every data group in Rust: no --data, no --define RUST_DATA_PILOT (use --retire all,-startup,-data)"); process.exit(2); }
if (retireNames.includes("startup") && !retireNames.includes("main_loop")) { console.error("--retire startup needs main_loop: the start-up list runs in its WinMain"); process.exit(2); }
if (dataRef && (!rust || rustCheck || retire || flag("--data"))) { console.error("--data-ref goes with --rust alone"); process.exit(2); }
// Every --retire row has a cargo feature (round 15, 2026-12-23; before: ls_common and the host parts only): retired_<name>, declared in
// src/rust/pathfinding/Cargo.toml, under which the module's Rust binds its callbacks straight to the other modules' Rust
// (tools/glue-rewire.mjs, src/rust/notes/round15-rewire.md). A new row needs nothing here: Cargo.toml declares the feature of every
// module of RUST_MODULES, INSTRUMENTS and HOST_PARTS. Sorted, so the same set in another order is the same cargo build. One more tag on
// the cargo folder; more than one: their number and a hash, so the folder's path stays short. retire.json carries them to spike-build.
const retireFeatures = retireNames.map((m) => "retired_" + m).sort();
{
  const declared = new Set([...readFileSync(join(repo, "src/rust/pathfinding/Cargo.toml"), "latin1").matchAll(/^(retired_\w+)\s*=/gm)].map((m) => m[1]));
  const missing = retireFeatures.filter((f) => !declared.has(f));
  if (missing.length) { console.error(`--retire: no cargo feature ${missing.join(", ")} in src/rust/pathfinding/Cargo.toml`); process.exit(2); }
}
const retireTag = retireFeatures.length === 0 ? "" : retireFeatures.length === 1 ? "-" + retireFeatures[0] : `-retired${retireFeatures.length}-${createHash("sha1").update(retireFeatures.join(",")).digest("hex").slice(0, 6)}`;
const rustFeatures = [...(rust ? INSTRUMENTS.map(([, f]) => f) : []), ...(rust ? hostParts.map(([, f]) => f) : []), ...(dataPilot ? ["data_pilot"] : []), ...dataSwitches.map((s) => "data_" + s), ...retireFeatures].join(",");
// --profile-units U1,U2 (2026-12-13, round 2 of the Rust port; 64-bit clang only): the listed units (paths as in
// vc6-matches.txt, e.g. game/gametarget.cpp) are compiled with clang's source-based coverage
// (-fprofile-instr-generate -fcoverage-mapping) and the exe links the profile runtime; it writes a .profraw at a normal
// exit (LLVM_PROFILE_FILE names it). llvm-profdata merge + llvm-cov report/export -object EXE give per-function and
// per-branch reach. Own output folder and exe name (suffix -prof), so no other build changes.
const profileUnits = opt("--profile-units") ? opt("--profile-units").split(",").map((u) => u.trim().replace(/\\/g, "/")).filter(Boolean) : [];
if (profileUnits.length && !x64) { console.error("--profile-units needs --compiler clang --arch x64"); process.exit(2); }
const profileFlags = ["-fprofile-instr-generate", "-fcoverage-mapping"];
// More than four retired modules: their number only (all 56 names make a file name Windows refuses; round 11).
const rustSuffix = (rustCheck ? "-rustcheck" : rust ? "-rust" : "") + (retire ? `-retire-${retireAll && !retireWithout.length ? "all" : retireNames.length > 4 ? `${retireNames.length}modules` : retireNames.join("-")}` : "") + (dataPilot ? "-datapilot" : "") + dataTag + (dataRef ? "-dataref" : "") + (profileUnits.length ? "-prof" : "");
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
const clangFlags = [...(x64 ? ["--target=x86_64-w64-mingw32", "-fms-extensions", "-g", "-ffp-eval-method=double", ...(dataRef ? ["-fdata-sections", "-fstandalone-debug"] : [])]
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
if (dataRef) {
  writeFileSync(join(out, "objs.rsp"), objs.map((o) => `"${o}"`).join("\r\n") + "\r\n");
  if (!failed) writeFileSync(definesFile, definesNow + "\n");
  console.log(`${units.length} units (${compiled} compiled, ${failed} failed): the data reference, not linked\n-> ${out}`);
  process.exit(failed ? 1 : 0);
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
    const vk = /^(vk_|rust_host_vk_)/.test(f);   // with the Vulkan host parts' glue (round 14 stage 2: rust_host_vk_device, rust_host_vk_draw)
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
// --retire host_jpeg (round 14 stage 2): the Rust compression path defines the entry points, so neither libjpeg nor the stub is linked.
const jpegRetired = retireNames.includes("host_jpeg");
const haveJpeg = !jpegRetired && existsSync(join(jpegSrc, "jcapimin.c"));
// RUST_HOST_JPEG (round 14 stage 2, the jpeg lane): the C library's eight public names become cpp_* (notes/host-cnames.md rule 2), the
// Rust defines the public ones and picks [Debug] RustHost. Those objects go to their own folder (jpeg-cpp), so a build without the
// define never links renamed objects. Only once the crate has the Rust side (src/rust/pathfinding/src/host_jpeg.rs): until the jpeg
// lane's commit a --rust build links the C library under its own names.
const jpegRenamed = defines.includes("RUST_HOST_JPEG") && existsSync(join(repo, "src", "rust", "pathfinding", "src", "host_jpeg.rs"));
const jpegRenames = jpegRenamed ? ["jpeg_std_error", "jpeg_CreateCompress", "jpeg_destroy_compress", "jpeg_finish_compress", "jpeg_start_compress",
  "jpeg_write_scanlines", "jpeg_set_defaults", "jpeg_stdio_dest"].map((n) => `${n}=cpp_${n}`) : [];
const stubs = x64 ? (retireNames.includes("data") ? [] : ["x64_stubs.c"]) : ["dx7guids.c"];   // x64: llvm-mingw's libdxguid has the GUIDs
if (haveJpeg) {
  const jdir = join(out, jpegRenamed ? "jpeg-cpp" : "jpeg");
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
    if (x64) { const t = runClang(join(jpegSrc, n + ".c"), obj, jpegRenames, [jdir, jpegSrc]); if (t) { failed++; console.log(`libjpeg compile failed: ${n}.c\n${t}`); } continue; }
    try { execFileSync(join(VC, "BIN", "CL.EXE"), ["/nologo", "/c", "/O2", "/MT", `/Fo${obj}`, join(jpegSrc, n + ".c")], { env: jenv, cwd: jdir, encoding: "latin1" }); }
    catch (e) { failed++; console.log(`libjpeg compile failed: ${n}.c\n${e.stdout}`); }
  }
} else if (!jpegRetired) {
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
  if (!fresh(obj, cpp)) { const t = runClang(cpp, obj, defines.filter((d) => d === "RUST_HARNESS_RETIRED"), []); if (t) { failed++; console.log(`compile failed: clang_support.cpp\n${t}`); } }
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
if (rust) { objs.push(cargoBuildRust(repo, rustFeatures || dataNone ? { features: rustFeatures, tag: dataDefault ? "rust-pathfinding" + retireTag : dataTag && !dataPilot ? "rust-pathfinding" + dataTag + retireTag + (opt("--out") ? "-" + basename(out) : "") : undefined } : {})); console.log(`Rust: ${objs[objs.length - 1]}${rustCheck ? " (check mode)" : ""}`); }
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
  // Round 15 step 0 (2026-12-23): what this link adds for --retire, for tools/spike-build.mjs, which links the same objects with cargo
  // (one source of truth: the RETIRE table stays here). Written for every 64-bit Rust build, empty without --retire.
  const retireLinkArgs = retireAliases.map(([, sym, rs]) => `-Wl,-Xlink=-alternatename:${sym}=${rs}`);
  if (retireLinkArgs.length) writeFileSync(join(out, "retire-args.rsp"), retireLinkArgs.map((a) => `"${a}"`).join("\n") + "\n");   // a command line holds 32,767 characters
  if (rust) writeFileSync(join(out, "retire.json"), JSON.stringify({ modules: retireNames, features: retireFeatures, aliases: retireAliases, linkArgs: retireLinkArgs }, null, 1) + "\n");
  const r = spawnSync(join(CLANG, "clang++.exe"), ["--target=x86_64-w64-mingw32", "-mwindows", "-static", "-o", `${exeName}.exe`,
    "@objs-x64.rsp", ...mingwLibs, ...(retireLinkArgs.length ? ["@retire-args.rsp"] : []), `-Wl,-Map=${exeName}.map`, "-Wl,--image-base,0x400000", "-Wl,-Xlink=-largeaddressaware:no", "-Wl,-Xlink=-highentropyva:no", ...(profileUnits.length ? ["-fprofile-instr-generate"] : []),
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
// --retire (round 7): the .text each retired module's unit(s) and glue keep in the exe, from the map (the unit keeps
// only what is not ported: static initialisers, constructors, console-command objects; the glue its shims and report).
if (retire && existsSync(join(out, `${exeName}.map`))) {
  const map = readFileSync(join(out, `${exeName}.map`), "latin1");
  const textOf = (src) => {
    const obj = `/obj/${src.replace(/\.(cpp|c)$/, "").replace(/\//g, "_")}.obj:(.text`;
    let n = 0;
    for (const l of map.split(/\r?\n/)) if (l.includes(obj)) n += parseInt(l.slice(9, 17), 16);
    return n;
  };
  for (const m of retireNames) {
    const r = RETIRE[m];
    console.log(`retired ${m}: .text kept ${r.units.map((u) => `${u} ${textOf(u)}`).join(", ")}, ${r.glue ? `${r.glue} ${textOf(r.glue)} bytes` : "no glue of its own"}; ${r.aliases.length} aliases`);
  }
}

// The address table SummonerFix's agent mode uses in the rebuilt exe (src/summonerfix/rebuilt.c): Sum.exe address,
// size (up to the next sum.symbols entry) and the rebuilt address of every symbol both builds know, joined through
// the names hybrid-build resolved (build/hybrid-all/hybrid-addrs.txt; run a full hybrid build first).
const dump = join(repo, "build", "hybrid-all", "hybrid-addrs.txt");
const mapPath = join(out, `${exeName}.map`);
if (x64 && existsSync(dump) && existsSync(mapPath)) {
  // The x64 exe's table, for the in-source agent mode: tools/addr-table.mjs (shared with tools/spike-build.mjs).
  // --retire: a retired module's public names exist only as /alternatename aliases, which the map does not list; their
  // rows (callstr, callt ...) take the Rust export's address.
  const n = writeX64AddrTable(repo, mapPath, join(out, `${exeName}.addr`), retireAliases);
  console.log(`address table: ${n} symbols (${exeName}.addr, against base 0x400000)`);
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
