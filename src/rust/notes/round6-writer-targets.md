# Round 6 scenario writer: targets (2026-12-16)

Written without a run (the writer never runs the game). Scenarios: `tools/repro/writer-ls-*.txt` on the writer's
branch and in `R6\scen-queue\`. Every one sets `#ini Debug StateTraceScripts=1` and binds `immortal` to Numpad1.
Kind: "player" = the game's own input (clicks, keys, conversations, cutscenes left to play); "harness" = an agent
command the game never makes. Shortcuts used: `exitto` (a level exit, keeps the story) to reach a level from the save
before it; `navgoto` / `npcgoto` (teleports to spots a player walks to); `npckill` / `npchp` (fights);
`callstr 4d5e20 NAME` (level_script_use as a click on an object or exit calls it); `callstr 46bb00` (an item given);
`level` (a new game) only for Masad's new-game intro. Conversations are paged by clicks on the first offered topic
(conversation-merden's point 245 214); the number of clicks follows the topic chains read from the *_dlg.tbl files
(R6\\writer\\trigpaths.txt): where each step adds a single topic, the first offered topic is the right one (Inferred).
One conversation per scenario, last (a talkto while a dialogue is open crashes; Esc with no dialogue opens the play menu).

| Scenario | Level script(s) | Save | Triggers aimed at | Path | Result |
|---|---|---|---|---|---|
| worldmap-ghost | worldmap, rand_forestnite1 | pt-07 | forced Ghost encounter (Ring of Light), stage-4 picker, Ghost-Intro / Dismount / Escape cs_ends | exitto + map clicks (player) + npchp/npckill | queued (no result at hand-off) |
| worldmap-phoenix | worldmap, rand_hills01 | pt-12 | forced Phoenix encounter, PHNX cs_ends | the same | queued (no result at hand-off) |
| worldmap-serpent(-v2) | worldmap, rand_forest01 | pt-14 | forced Serpent encounter, Serpent cs_ends | the same | v1 RAN, repeatable, 15,000 frames; no encounter (leader stood still after the far clicks), so only the world map init/frame/roll reached; v2 (clicks round the leader) queued |
| worldmap-khosani | worldmap, rand_hills01, khosanistrng | pt-10 | $hills001 -> rand-hills01_v3, GotoKhosani, goto_khosanistrng | navgoto on the map + clicks | queued (no result at hand-off) |
| lpalaceint-sneak | lpalaceint | pt-04 | act-1 init, Joseph's talk, caught x4 (sneak frame, remarks, $Teleport001), King-Meeting-Aoqi, use, Yago's talk | exitto, npcgoto, navgoto, callstr, talk | queued (no result at hand-off) |
| lpalaceint-v2 | lpalaceint | pt-08 | v2 init, Yago's and the king's talks, Jekhar action, King-Audience-B | exitto, npcgoto, talk | queued (no result at hand-off) |
| masad-newgame | masad | pt-01 | Game-Pre-Intro / Game-Intro cs_ends, gathering, Nath's talk, Barbarian-Intro, use worldmap1, leaving cs_end | level (harness), npcgoto, navgoto, npckill, callstr | queued (no result at hand-off) |
| masad-v2 | masad | pt-20 | masad_v2 init, ls_masad_reset_fire, use worldmap1 | exitto, callstr | queued (no result at hand-off) |
| sewer | sewers (sewer) | pt-04 | six remarks, scene_a, crate (thieves), doll, uses, gate-wheel actions | navgoto, npckill, callstr, talkto | queued (no result at hand-off) |
| sewerboss | sewers (sewerboss) | 02 | TB-Intro, cs_end, avoid spline, golems dead, use, leave | navgoto, npckill, callstr, exitto | queued (no result at hand-off) |
| wolongcaverns | wolong_caverns | pt-22 | init, plants remark, trap 1, poison trap, switches (trap 2), Plant01- cure, $healpoint's three cases (Hand-Restoration), Ngaru's Ghost, Balis's maze actions | exitto, navgoto, callstr (use, item), talk | queued (no result at hand-off) |
| liangshan | liangshan | pt-26 | eight remarks, poison, soldier and guardian talks, SERP-PHNX-Intro, riders dead, use, waves 1-4 (if EnemyAttack) | navgoto, npcgoto, npckill, talk, callstr | queued (no result at hand-off) |
| jadetemple | jadetemple | pt-28 | Tiger-Ghost-Intro, riders dead, Murod-Intro / Trans / Death cs_ends, CheckScales, EndCutscene -> finish | navgoto, npckill, callstr (item), talk | queued (no result at hand-off) |
| jadetemple-v2 | jadetemple | pt-33 | v2 init, the four riders' chain, Laharah, fade to the map | exitto, npckill | queued (no result at hand-off) |
| forest-tome | rand_forest01 | pt-33 | v6 init, EnterTome | exitto, talk | queued (no result at hand-off) |
| catacombs | catacombs | pt-06 | three remarks, pedestals (balls), king tombs, maindoor, Carados-Intro, boss dead | exitto, navgoto, callstr, npckill | queued (no result at hand-off) |
| ionaext | ionaext | pt-05 | Nar-Iona -> IonaIntro, three camera triggers, ROSL-Intro, abbot's talk, GoUp/GoDown/GoHome | exitto, navgoto, talk | queued (no result at hand-off) |
| ionaext-lift / eleh-lift | ionaext / eleh | pt-06 / pt-20 | GoUp / TopFloor actions, the fade-place frames | npcgoto, talkto + clicks | queued (no result at hand-off) |
| wolongcaverns-balis | wolong_caverns | pt-22 | MazeEnd, demilich sequence | exitto, talkto + clicks | queued (no result at hand-off) |
| wolong-sizhe | wolong | pt-21 | CheckItems | talkto + clicks | queued (no result at hand-off) |
| jadetemple-qifeng | jadetemple | pt-30 | EndCutscene, finish | talkto + clicks | queued (no result at hand-off) |
| console | machinery console commands, savegame::write | pt-03 | No_cutscenes, do_frame_callback, dont_load_fx, Preparse_scripts, gamestage, door_open/close/toggle, savegame, savenow | console + harness | queued (no result at hand-off) |
| worldmap-console | worldmap | pt-02 | random_encounters, iw | console | queued (no result at hand-off) |
| ionaext02 | iona_ext2 | pt-32 | init, Yago's talk -> ROSL-GreatLibrary, leave | exitto, talk | queued (no result at hand-off) |
| ikaemos | ikaemosext, ikaemosbottomint, ikaemosu | pt-13 | Nar-Ikaemos, bottom init, slots / main door, Bellias02, Box01, IkmsPKing-Intro, boss killed | exitto, callstr, navgoto, npckill | queued (no result at hand-off) |
| ikaemosext2 | ikaemosext2 | pt-39 | Nar-IkaemosAct4 | exitto | queued (no result at hand-off) |
| eleh | eleh | pt-19 | JoinJoseph / floors actions, portcullis, use | talk, navgoto, callstr | queued (no result at hand-off) |
| wolong | wolong | pt-20 | init, Nar-Wolong, use, AddRosalind / CheckItems / GotDraught | exitto, talk, callstr | queued (no result at hand-off) |
| wolong2 | wolong2 | pt-24 | alert talk, fights 1-4, reinforcements, PIJN-Intro / Death cs_ends, actions, uses | navgoto, npckill, talk, callstr | queued (no result at hand-off) |
| khosanistrng-act1 | khosanistrng | pt-10 | Nar-KhosaniStronghold, guardian talks, gates, Ulsadana's talk, actions | exitto, navgoto, talk | queued (no result at hand-off) |
| khosanilab-salamanka | khosani_lab | 08 | GiantSalamanka Intro / Trans1 / Trans2 / Death cs_ends, leave | navgoto, npchp, npckill, exitto | queued (no result at hand-off) |
| lenele1b-1c | slums (grate use), courtyard (lenele1c) | pt-03 | grate use, Flece-Intro / p2 cs_ends, lenele1c use | callstr, exitto, navgoto | queued (no result at hand-off) |
| slums-ken / slums-prost | slums | pt-03 | the 3-unit remark triggers | talkto (player) | queued (no result at hand-off) |
| slums-gorbus / slums-beggar | slums | pt-03 | CheckReleaseOrder / CheckEyes (topic chains from lenele1b_dlg.tbl) | talkto + clicks | queued (no result at hand-off) |
| lenele-act2 | courtyard (1d, 1e), lenele1aa, lenele1ab | pt-07 | Nar-Act2, FISH-trout02, lpalaceint use, cart, sewer use, v2 inits | exitto, callstr, navgoto | queued (no result at hand-off) |
| lenele1aa | lenele1aa | pt-03 | first-visit init, cart, Jekhar talk, use | exitto, navgoto, callstr | queued (no result at hand-off) |
| tancredhouse | tancredhouse (v3) | pt-17 | v3 init, DieTancred | exitto, talkto + clicks | queued (no result at hand-off) |
| lenele2d | lenele2d | pt-16 | Pedrog talk, PedrogLead, use | npcgoto, clicks, callstr | queued (no result at hand-off) |
| lenele2aa-2ab | lenele2aa, lenele2ab | pt-17 | victim, Sir Horum, uses, ask help, agree | npckill, callstr, exitto, talkto | queued (no result at hand-off) |
| lenele2aa-kothudin | lenele2aa | pt-17 | psycho_chat_done | talkto + clicks | queued (no result at hand-off) |
| lenele3 | lenele3d, lenele3a, sewers (sewer_v3) | pt-33 | Nar-LeneleAct4, uses, leave hooks, sewer_v3 init | exitto, callstr | queued (no result at hand-off) |
| templeint-myth | temple_inside (TempleInt) | pt-16 | Hierophant's actions, UrathMyth cutscenes and cs_end, use | exitto, talk, callstr | queued (no result at hand-off) |
| grassland-korel | rand levels (grassland) | 05 | KorelHostile | talk | queued (no result at hand-off) |
| grassland-zane | rand levels (grassland) | 06 | ZaneHostile | talk | queued (no result at hand-off) |

Not written (covered by existing scenarios or a porter's): khosanilab rooms (khosani-rooms), khosanilab2 (lateboss-pyrul),
ikaemosl2 (writer-late_bosses-titus-exitto, lateboss-titus), templeint_v2 tiger (tiger-fight, ls_temples-temple-tiger),
templeint2 (evil_joseph-fight, ls_temples-templeint2-ending1/2), lpalaceint02 (ls_temples-palace02), the stage-9 / 15
world map pickers (ls_world-worldmap-stage9 / 15). No path: the test level (left out of the 48-level run).
