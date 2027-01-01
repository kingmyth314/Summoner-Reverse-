//! Steps of help for the quests, in our own words (round 23, src/rust/notes/r23-guide.md, which names the source of every one). Not in the original.
//!
//! The one step that counts is the last whose sign the book shows, also when an earlier sign is missing: who skips a talk does not get old advice. (The
//! journal's own rule stops at the first missing flag.) A step has up to three hints: the direction; the person or place; the exact thing to do. A hint
//! may name what the player has not met yet, but only what this step needs. What could not be proved from the tables or the level scripts is left out.
use super::model::{Book, Heard, Quest, QuestState};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// A sign that a step is reached.
#[derive(Clone, Copy)]
enum When {
    /// This flag of the story is set (`Book::flags`).
    Flag(&'static str),
    /// The party carries this, named as in items.tbl.
    Item(&'static str),
    /// This speaker (without the "#..." mark) was asked this topic (as in the table, without quotes and brackets).
    Said(&'static str, &'static str),
    /// The quest stands in the journal, or did once.
    Had(i32),
    Done(i32),
    /// The place of this name was visited, in any of its versions.
    Been(&'static str),
    /// This one level was visited: a place that has changed.
    Level(i32),
    All(&'static [When]),
}
use When::*;

/// What ends a quest that is not finished: a flag of the story after which the journal drops it.
#[derive(Clone, Copy, PartialEq)]
enum Until {
    Never,
    RingOfLight,
    BothRings,
    Murod,
    LastDemon,
    Siege,
}
use Until::*;

// ---- the main story --------------------------------------------------------------------------------------------------------------------------------

/// What a point of the story is to "Where next".
#[derive(Clone, Copy, PartialEq)]
enum Way {
    /// The story goes on here.
    On,
    /// Only for the quest's own entry: it waits for others.
    Wait,
    /// One of several ways that are open at the same time; the number tells which belong together. Without hints: this way is done.
    Fork(u8),
}
struct Point {
    way: Way,
    /// The quests it moves on; the first open one gives "Where next" its name.
    quests: &'static [i32],
    /// Any one of them.
    when: &'static [When],
    say: &'static [&'static str],
}
const fn on(quests: &'static [i32], when: &'static [When], say: &'static [&'static str]) -> Point {
    Point { way: Way::On, quests, when, say }
}
const fn wait(quests: &'static [i32], when: &'static [When], say: &'static [&'static str]) -> Point {
    Point { way: Way::Wait, quests, when, say }
}
const fn fork(n: u8, quests: &'static [i32], when: &'static [When], say: &'static [&'static str]) -> Point {
    Point { way: Way::Fork(n), quests, when, say }
}
const LENELE: &[When] = &[Been("Lenele Old City"), Been("Lenele Outskirts"), Been("Lenele Marketplace"), Been("Lenele Temple Plaza"), Been("Lenele Crown District"), Been("Lenele City")];
const DEMONS: &[i32] = &[15, 16, 17, 18];

/// The main story in its order.
const STORY: &[Point] = &[
    // ---- act 1 ----
    on(&[0], &[Had(0)], &["The village is lost. Leave it by the river.", "Speak to Nath, then cross the bridge to the mill: the miller has a boat.", "One strong soldier guards the way to the boat. Beat him, take the boat and walk to Lenele on the map."]),
    on(&[0], &[Flag("masad_talked_to_nath")], &["The river is the way out.", "Cross the bridge to the mill: the miller has a boat.", "One strong soldier guards the way to the boat. Beat him, take the boat and walk to Lenele on the map."]),
    on(&[0], &[Flag("masad_barb")], &["Only one strong soldier stood between you and the river.", "The boat lies at the mill, across the bridge.", "When the soldier is beaten, take the boat and walk to Lenele on the map."]),
    on(&[0], &[All(&[Had(0), Been("World Map")])], &["You are out of the village. Yago said he would be in Lenele.", "The map shows the name of the city.", "Walk to Lenele and go in."]),
    on(&[0], LENELE, &["Yago said he would be in Lenele. Someone in the city knows you.", "Go to the Marketplace.", "Walk about the Marketplace until Jekhar speaks to you."]),
    on(&[0], &[Flag("lenele1aa_jekhar_talk"), Said("Jekhar", "Hail")], &["Yago lives in the royal palace now.", "Walk on from the Marketplace toward the palace. The guards will not let you in.", "Go up to the palace gate all the same: Flece finds you there and knows another way."]),
    on(&[0], &[Flag("lenele1c_flag_found_flece")], &["There is a way into the palace from below.", "Enter the sewers by the grate in the Marketplace. It opens now that Flece is with you.", "Talk to the brass golems who still work: they open the gates for you."]),
    on(&[0], &[All(&[Flag("lenele1c_flag_found_flece"), Been("Lenele Sewers")])], &["You are on the right way: the sewers lead to the palace.", "Talk to the brass golems who still work: they open the gates for you."]),
    on(&[0], &[Flag("sewers_st_gate_riddle")], &["The gates A1 and B1 are never open at the same time.", "In solo mode one of the two can go through a gate while the other stays behind with the golem.", "Ask the golems of the rooms A and B for their gates and go on to room C. A golem there opens A1 and B1 together. The way to the palace lies behind."]),
    on(&[0], &[Been("Lenele Palace Aqueduct")], &["The palace is close. Something still bars the way.", "Broken golems and an iron one guard the aqueduct.", "Beat the golems of the aqueduct and go on into the palace."]),
    on(&[0], &[Flag("tb_killed")], &["Nothing bars the way any more.", "Go on through the aqueduct, into the palace."]),
    on(&[0], &[Been("Lenele Palace")], &["Flece goes alone. The guards must not see her.", "Yago's rooms are on the third floor. Wait until a guard looks away, then pass behind him.", "A servant's clothes calm the guards of the lower floors, but those above still bar her way. If you are caught you only start again."]),
    on(&[0], &[Flag("got_suit")], &["Flece has servant's clothes. They only help on the lower floors.", "Yago's rooms are on the third floor.", "Above, wait until a guard looks away, then pass behind him. If you are caught you only start again."]),
    on(&[0], &[Flag("lpalaceint_yago_found")], &["You have found Yago.", "Speak with him in the palace.", "Hear him out until he gives you a ring."]),
    wait(&[3, 4], &[Had(3), Had(4)], &["Ask the wise men first.", "The monastery of Iona lies east of Lenele.", "Speak to Abbot Laurent."]),
    wait(&[6], &[Had(6)], &["First you need the rings.", "Follow the quests for the single rings.", "When you have all four, go back to Lenele."]),
    on(&[1], &[Flag("got_ring_of_darkness")], &["The ring is on an island.", "Iona lies east of Lenele. Travel to its monastery.", "Go up to Abbot Laurent. When you come near him, Rosalind joins you."]),
    wait(&[3], &[Flag("iona_ext_found_rosalind")], &["Bring home what you have learned.", "Take the Ring of Light first; then the court of Lenele can help with the others.", "After the audience in the palace, ask Queen Galienne about the Ring of Stone."]),
    wait(&[4], &[Flag("iona_ext_found_rosalind")], &["Bring home what you have learned.", "Take the Ring of Light first; then the court of Lenele can help with the others.", "After the audience in the palace, ask Prince Sornehan about the Ring of Fire."]),
    on(&[1], &[Flag("iona_ext_found_rosalind")], &["The way down begins with a key.", "Brother Ovaard guards the Crypt of Kings.", "Ask Brother Ovaard for the key to the crypt."]),
    on(&[1], &[Flag("ionaext_st_got_ovaard_key")], &["You have the key; the door does not look like one.", "Go to the minor library, where the novices learn.", "One of the bookcases there is the door. Open it with the key and go down."]),
    on(&[1], &[Been("Iona Catacombs"), Flag("catacombs_st_riddle_spheres")], &["Two dark spheres stand on pedestals in the catacombs.", "Both spheres must be lit.", "Use both spheres, then walk to the great door with the skull: it opens. Heal first, Sir Carados waits behind it."]),
    on(&[1], &[All(&[Flag("ball1_used"), Flag("ball2_used")])], &["Both spheres are lit.", "Go to the great door with the skull.", "Walk up to it and it opens. Heal first, Sir Carados waits behind it."]),
    on(&[1], &[Flag("maindoor_open")], &["The great door is open.", "Sir Carados guards the ring.", "Heal, go in and beat him."]),
    on(&[1], &[Flag("catacombs_boss_dead")], &["Sir Carados is beaten.", "The ring is in the crypt he guarded.", "Search the crypt and take the Ring of Light."]),
    // ---- act 2 ----
    on(&[1], &[Flag("got_ring_of_light")], &["You have the ring. Someone wants to see it.", "Go back to Lenele and to the palace.", "Speak to Yago in the palace."]),
    on(&[2, 1], &[Flag("talked_to_yago")], &["You are expected.", "The king waits in the throne room of the palace.", "Walk up to King Bellias and hear him, the queen and the prince."]),
    fork(1, &[4], &[Flag("found_jekhar")], &["The court can help you with the Ring of Fire.", "Prince Sornehan is in the palace.", "Ask him about the rings and how to get in to the Khosani, until he sends you to the Temple of Urath."]),
    fork(1, &[4], &[Flag("got_dagger_quest")], &["You need a token of friendship for the Khosani.", "It is kept in the Temple of Urath in Lenele.", "Ask the Hierophant for the Blade of Tarun."]),
    fork(1, &[4], &[Flag("got_dagger"), Item("Blade of Tarun")], &["The Khosani do not show their city to strangers. Let them find you.", "Travel in the hills until Khosani warriors stop you.", "Show them the dagger. If you meet others in the hills, leave and walk on there: they do not come every time."]),
    fork(1, &[4], &[Flag("found_khosani"), Been("City of the Khosani")], &["You have found the city of the Khosani, Saanavarh.", "The Guardian of the Stone Portal stands at its gate.", "Speak with the Guardian and show him the Mark."]),
    fork(1, &[4], &[Flag("khosani_strng_talked_to_portal")], &["Their queen will hear you.", "Go to the Council Chamber of Saanavarh.", "Answer the Ulsadana and present your companions to her."]),
    fork(1, &[4], &[Flag("khosani_strng_ulsadana")], &["You must pass the Ordeal.", "The Guardian of the Stone Portal takes you to the labyrinth.", "Listen to the voice at each door. Do not step on the symbol in the first hall. Remember the runes and their numbers. Heal before the last test, a giant salamanka."]),
    fork(1, &[4], &[Been("Labyrinth of the Khosani")], &["You are in the Ordeal. Listen to the voice at each door.", "Do not step on the symbol in the first hall. Remember the runes and their numbers.", "Heal before the last test, a giant salamanka. The ring is behind it."]),
    fork(1, &[4], &[Flag("sal_killed")], &["The last test is passed.", "The Ring of Fire is here in the labyrinth.", "Take the ring."]),
    fork(1, &[4], &[Flag("got_ring_of_fire")], &[]),
    fork(1, &[3], &[Flag("found_jekhar")], &["The court can help you with the Ring of Stone.", "Queen Galienne is in the palace.", "Ask her how to find Ikaemos and who can help you."]),
    fork(1, &[3], &[Flag("got_map_quest")], &["Tancred lives in the Old City.", "His house is locked. One of his men has the key.", "Get the key from Starvus the Skulk in the Old City, go in and ask Mahri the Crooked for a map."]),
    fork(1, &[3], &[Flag("got_apothecary_quest")], &["The apothecary goes to the swamp for his plants.", "His shop is in the Old City, near the bridge to Burcan's Island.", "Ask the Apothecary for a map of the swamp and buy it for 10 gold."]),
    fork(1, &[3], &[Flag("got_ikaemos_map")], &["Now you can find the swamp.", "Ikaemos lies in the south-east of Medeva. Cross the swamp to the palace.", "In the upper level of the palace stands a statue with four slots for daggers. One dagger is on that floor, three are in the lower chambers. With all four in place the way to the king opens."]),
    fork(1, &[3], &[Been("Ikaemos Palace Upper Level"), Been("Ikaemos Palace Lower Chambers")], &["The way to the king of this palace is shut.", "In the upper level stands a statue with four slots for daggers.", "One dagger is on that floor, three are in the lower chambers. With all four in place the way opens."]),
    fork(1, &[3], &[Flag("ikaemos_main_door")], &["The way to the king is open.", "He is long dead, and still strong.", "Heal first, then go through the open door and beat the Priest King."]),
    fork(1, &[3], &[Flag("ikaemos_boss_killed")], &["The Priest King is beaten.", "The Ring of Stone was his.", "Take the ring."]),
    fork(1, &[3], &[Flag("got_ring_of_stone")], &[]),
    on(&[6], &[All(&[Flag("got_ring_of_fire"), Flag("got_ring_of_stone")])], &["You have the four rings. It is time to go back.", "Travel to Lenele. Much has happened there.", "Do not hurry through the gate: speak first with Pedrog outside the walls."]),
    on(&[6], &[Level(49)], &["Lenele is held by the enemy.", "A friend of Flece waits outside the walls.", "Speak with Pedrog. He shows you another way in."]),
    on(&[6], &[Flag("pedrog_talk")], &["Lenele is held by the enemy. Do not use the gate.", "Pedrog outside the walls shows you the way through the sewers.", "Go through the sewers to the Old City and into Tancred's house. Yago and the queen are there."]),
    on(&[6], &[Flag("found_galienne")], &["Only Joseph and Flece go on from here.", "Go through the occupied city to the Temple of Urath.", "Enter the temple and walk to the altar. Be ready for a hard fight."]),
    on(&[6], &[Flag("sornehan_played")], &["You are in the temple. You are not alone.", "Go on to the altar.", "Heal first: one of the emperor's riders attacks you there. Beat him."]),
    // ---- act 3 ----
    on(&[7], &[Flag("act2_done")], &["Flece is alone and has lost her gear. Look for armour first.", "Speak with the slaves of the tower. One of them has seen Joseph.", "Jinghui, among the slaves, tells you where he is held."]),
    on(&[7], &[Flag("eleh_st_slave_talk")], &["His cell is at the very bottom, the key is at the very top.", "The Tomb Key lies on the highest floor, near the foreman's hut. The lift golem carries you.", "Take the key, ride down to the lowest floor and open the cell. Speak with Joseph until he comes along."]),
    on(&[7], &[Item("Tomb Key")], &["You have the key to his cell.", "The cell is at the very bottom. The lift golem carries you.", "Open the cell on the lowest floor and speak with Joseph until he comes along."]),
    on(&[8], &[Flag("found_joseph")], &["Healers live near a lake in the south.", "Travel from Eleh to the village of Wolong. Rosalind waits in the forest west of it.", "Find Rosalind there and speak with Sizhe, who is with her."]),
    wait(&[9], &[Had(9)], &["The ring is where the lake dragon lives.", "Heal Joseph's hand first: the way is the same.", "The ring is deep in the caverns of Wolong, past the maze of ice."]),
    wait(&[10], &[Had(10)], &["This ring comes last of the four.", "Look for the other three first.", "Heal Joseph's hand, then free Wolong. Jekhar knows more."]),
    wait(&[11], &[Had(11)], &["Someone you know has it, but he is not here yet.", "Heal Joseph's hand first.", "When you come back from the caverns of Wolong you will meet him in the village."]),
    wait(&[12], &[Had(12)], &["The one who knows about it is not here yet.", "Heal Joseph's hand, then free Wolong.", "Then ask Jekhar in Wolong."]),
    on(&[8], &[Flag("found_rosalind2")], &["Rosalind has found the healers.", "Sizhe is with her in the forest west of Wolong.", "Ask Sizhe how the prophecy can be fulfilled, until he tells you what he needs."]),
    on(&[8], &[Flag("wolong_st_gatherer_quest")], &[
        "All four things are in the village and the forest around it.",
        "The knife belongs to Gulan, the bowl to Minhe, the charcoal to Anzhi, who lost his box. Zhimin's bird can catch the carp.",
        "Peizhi gives you a fruit for Zhimin's bird. Anzhi's box lies in the forest near Rosalind and Sizhe. Ask Gulan and Minhe openly. Then bring all four to Sizhe.",
    ]),
    on(&[8], &[All(&[Flag("wolong_st_gatherer_quest"), Item("Onyx Carp"), Item("Gulan's Knife"), Item("Stick of Charcoal"), Item("Minhe's Bowl")])], &["You have all four things.", "Bring them to Sizhe, in the forest west of Wolong.", "Drink what he makes of them."]),
    on(&[8], &[Flag("got_draught")], &["The draught does not last. Be quick.", "The caverns are on the far side of the village, up the platforms.", "Look for the plants in the caverns and use one of them. After that go on to the Pool of Wonders."]),
    on(&[8, 9], &[Flag("wc_nali_used")], &[
        "The pool lies behind a maze of ice.",
        "Balis knows the way, but he wants something for it.",
        "Kill Azha the Archlich, give Balis his bone and let him lead you. Get the ring from Ngaru's Ghost, then step to the water.",
    ]),
    wait(&[9], &[Flag("wc_nali_used")], &["The ring is where the lake dragon lives.", "Go deep into the caverns of Wolong, past the maze of ice.", "Speak with Ngaru's Ghost and tell him that you need the ring."]),
    on(&[8, 9], &[All(&[Flag("wc_nali_used"), Flag("wc_balis_friend")])], &["Balis is your friend now.", "Let him lead you through the maze of ice.", "Get the ring from Ngaru's Ghost, then step to the water of the pool."]),
    on(&[8], &[All(&[Flag("wc_nali_used"), Flag("wc_picked_up_ring")])], &["You have the plant and the ring. One step is left.", "Go to the Pool of Wonders.", "Step to the water."]),
    wait(&[12], &[Flag("got_ring_of_water")], &["The one who knows about it is in Wolong.", "Free Wolong from Pijian first.", "Then ask Jekhar there."]),
    on(&[14, 11], &[Flag("got_ring_of_water")], &["The hand is healed. Now others need your help.", "Leave the caverns for the village of Wolong.", "There is fighting in the village. Heal before you go, and speak with the soldiers of the Jade Temple there."]),
    on(&[14, 11], &[Level(28), Flag("wolong2_force_alert"), Flag("wolong2_force_recruit")], &["The fight for Wolong has begun.", "Pijian stands with his soldiers in the village.", "Go down the main street to General Pijian. Let the soldiers of the Jade Temple fight beside you."]),
    on(&[11], &[Flag("wolong2_pijian")], &["Wolong is free. Someone you know has the ring.", "Speak with Aoqi, the leader of the Jade Temple.", "Then look for Jekhar in the village and ask him about the gift. He gives you the Ring of the Four Winds and joins you."]),
    wait(&[10], &[Flag("got_ring_of_wind")], &["You are not strong enough yet.", "First the Ring of the Forest.", "Go to Liangshan, north-east of Wolong."]),
    on(&[12], &[Flag("got_ring_of_wind")], &["The forest of Liangshan is haunted.", "It lies east and a little north of Wolong. Look for the shrine behind the old village.", "Speak with the Guardian of the Shrine to the end, then defend the shrine: soldiers come in waves over the bridge, General Wentao last. Then speak with the Guardian again."]),
    on(&[12], &[Been("Liangshan Forest")], &["The forest is haunted, and the emperor's soldiers are on their way.", "Look for the shrine behind the old village.", "Speak with the Guardian of the Shrine to the end, then defend the shrine: soldiers come in waves over the bridge, General Wentao last. Then speak with the Guardian again."]),
    on(&[12], &[Flag("liangshan_flag_wave1")], &["The shrine is under attack.", "Soldiers come in waves over the bridge, General Wentao last.", "Beat them all, then speak with the Guardian of the Shrine."]),
    on(&[12], &[Flag("liangshan_flag_finished_quest")], &["The shrine is safe.", "The Guardian of the Shrine has something for you.", "Tell him that Wentao is beaten."]),
    on(&[10], &[Flag("got_ring_of_forest")], &["The emperor waits for you.", "Travel to the Jade Temple, close to the Tower of Eleh.", "Two of the riders guard it. Beat them, then go up to Murod. He fights twice, the second time in another shape. The ring is yours when he falls."]),
    on(&[10], &[All(&[Flag("got_ring_of_forest"), Been("The Jade Temple")])], &["The emperor is in this temple.", "Two of the riders guard the door.", "Beat them, then go up to Murod. He fights twice, the second time in another shape. The ring is yours when he falls."]),
    on(&[10], &[All(&[Flag("tiger_dead"), Flag("ghost_dead")])], &["The door is open.", "Heal, then go up to the emperor.", "Murod fights twice, the second time in another shape. The ring is yours when he falls."]),
    // ---- act 4 ----
    on(&[], &[Flag("got_ring_of_jade")], &["The emperor is dead, but it is not over. You are needed elsewhere.", "Speak with Qifeng in the Jade Temple.", "Tell her that you are ready to leave. Do first what is left to do in Orenia: with her help the story leaves this land."]),
    on(DEMONS, &[Flag("act3_finished")], &["Return to the people who made the first rings.", "They live in Saanavarh; ask at their gate.", "Speak with the Guardian of the Stone Portal until he sends you on, then with the Ulsadana in the Council Chamber."]),
    on(DEMONS, &[Flag("khosanistrng_st_Ulsadana_must_speak")], &["The Guardian has let you in: their queen decides.", "The Ulsadana sits in the Council Chamber.", "Tell her how you were deceived and follow her talk to the end, until she sends you for the scrolls."]),
    on(DEMONS, &[Flag("open_yago")], &["The scrolls were stolen long ago, and you have visited the thieves' home.", "Travel to Iona.", "Look for Yago on the island and hear him out. He knows where the scrolls are now."]),
    on(DEMONS, &[Flag("found_yago")], &["The scrolls are in Lenele, but not all four of you can go.", "Joseph and Flece wait outside; Jekhar and Rosalind go on through the city to the palace.", "Fight Sornehan and Galienne in the palace. You can only leave with the scrolls."]),
    on(DEMONS, &[Flag("lenele3_intro")], &["Jekhar and Rosalind go on alone. The scrolls are in the palace.", "Go through the ruined city to the palace.", "Fight Sornehan and Galienne there. You can only leave with the scrolls."]),
    on(DEMONS, &[Flag("got_scrolls")], &["You have what Saanavarh asked for.", "Bring the scrolls to the Khosani.", "Talk with the Ulsadana and give her the scrolls. You get the Ring of Fire."]),
    wait(&[15, 16, 18], &[Flag("khosani_st_got_fire_ring")], &["First the demon that is nearest.", "Pyrul is shut up in the labyrinth of Saanavarh.", "Beat him with the Ring of Fire. Then the Khosani give you the next rings."]),
    on(&[17], &[Flag("khosani_st_got_fire_ring")], &["One demon is very near.", "Pyrul is shut up in the labyrinth of Saanavarh.", "Fight your way through the labyrinth to Pyrul's door. Beaten, he is caught in the Ring of Fire; go back to the Guardian of the Stone Portal afterwards."]),
    on(&[15, 16, 18], &[Flag("trapped_pyrul")], &["The first demon is caught. The next rings are ready.", "Leave the labyrinth and go back to the gate of Saanavarh.", "Speak with the Guardian of the Stone Portal. He gives you the Ring of Stone and the Ring of Light."]),
    fork(2, &[15], &[Flag("khosani_st_got_light_and_stone")], &["The demon of light sits where you found the ring of light.", "Travel to the monastery of Iona.", "Beat Luminar with the Ring of Light in your bag. Without the ring you cannot hurt him."]),
    fork(2, &[15], &[Flag("trapped_luminar")], &[]),
    fork(2, &[16], &[Flag("khosani_st_got_light_and_stone")], &["The demon of stone sits where you found the ring of stone.", "Travel to Ikaemos and go down into the palace.", "Beat Titus with the Ring of Stone in your bag."]),
    fork(2, &[16], &[Flag("trapped_titus")], &[]),
    wait(&[18], &[Flag("khosani_st_got_light_and_stone")], &["The last ring needs time.", "Catch the demons of stone and light first.", "When both are caught, go back to Saanavarh: speak with the Ulsadana, then with the Guardian of the Stone Portal."]),
    on(&[18], &[All(&[Flag("trapped_luminar"), Flag("trapped_titus")])], &["Three demons are caught. The last ring should be ready.", "Go back to Saanavarh.", "Speak with the Ulsadana in the Council Chamber to the end, then with the Guardian of the Stone Portal. He gives you the Ring of Darkness."]),
    on(&[18, 19], &[Flag("ready_for_end")], &["Now only the last demon is left.", "Go to the Temple of Urath in Lenele.", "Finish everything else before you enter: you cannot leave the temple until Machival is beaten."]),
    on(&[18, 19], &[Flag("mach_intro")], &["The last fight has begun. There is no way back now.", "Three stand against you, one after the other. Save your strength and your potions.", "Machival comes last. He is the demon you came for."]),
    on(&[18, 19], &[All(&[Flag("urath_killed"), Flag("joseph_killed")])], &["Two are beaten. Only the demon himself is left.", "Beat Machival."]),
    on(&[19, 18], &[Flag("mach_killed")], &["All demons are caught. The last choice is yours.", "The forge lies below the temple; the other way leads back out.", "Go on to the forge, or walk out of the temple. Each way ends the story differently. In a game that you have loaded since he fell, only the way out is left."]),
    // ---- quests that only wait ----
    wait(&[19], &[Had(19)], &["First the last demon must be caught.", "He is in the Temple of Urath.", "When he is beaten you choose: go on to the forge below the temple, or walk back out. Each way ends the story differently."]),
    wait(&[5], &[Had(5)], &["The woman in white is far away. The story will bring you to her.", "She leads the Society of the Jade Temple in Orenia.", "This settles itself when you speak with Aoqi in Wolong, much later."]),
    wait(&[5], &[Been("Wolong")], &["You are in the right place.", "Aoqi comes to Wolong with her soldiers.", "Finish the healing in the caverns and speak with Aoqi afterwards."]),
    wait(&[13], &[Had(13)], &["This is a goal for the whole journey.", "First the emperor, then the kingdom.", "Follow the other quests of the main story."]),
    wait(&[13], &[Flag("bothdead")], &["The throne is empty, but the demons are free.", "The rings of the Khosani can hold them.", "Follow the quests for the four demons."]),
];
/// Where the ways of a fork lead, by words of the place's name.
const TOWARD: &[(i32, &str)] = &[(4, "Khosani"), (3, "Ikaemos"), (15, "Iona"), (16, "Ikaemos")];

// ---- side quests -----------------------------------------------------------------------------------------------------------------------------------

struct Station {
    /// Any one of them; none: the start.
    when: &'static [When],
    say: &'static [&'static str],
}
struct Help {
    quest: i32,
    until: Until,
    at: &'static [Station],
}
const fn st(when: &'static [When], say: &'static [&'static str]) -> Station {
    Station { when, say }
}
const fn h(quest: i32, until: Until, at: &'static [Station]) -> Help {
    Help { quest, until, at }
}

const HELP: &[Help] = &[
    h(21, BothRings, &[
        st(&[], &["Hunt in the sewers.", "Every bacite there can leave a tail.", "Bring the tails to Merden in the Old City: 50 gold each, as often as you like. The journal never ticks this one off."]),
        st(&[Item("Bacite Tail")], &["You have a tail.", "Merden pays for it.", "Bring the tails to Merden in the Old City: 50 gold each, as often as you like. The journal never ticks this one off."]),
    ]),
    h(22, RingOfLight, &[
        st(&[], &["The thief has a shop.", "Speak to the Apothecary in the Old City.", "Ask the Apothecary for the eyes. He wants something in exchange."]),
        st(&[Had(23)], &["The Apothecary will trade.", "First bring him what he wants.", "See the quest The Salamanka's Tongue."]),
        st(&[Done(23), Item("Bottle with Eyes")], &["You have what the beggar lost.", "He sits in the Old City.", "Give the bottle to the beggar with no eyes."]),
    ]),
    h(23, RingOfLight, &[
        st(&[], &["The beast lives outside the city.", "Walk in the hills west of Lenele on the map until you are stopped.", "Kill the Fire Salamanka there. It leaves its tongue; bring that to the Apothecary."]),
        st(&[Item("Salamanka Tongue")], &["You have the tongue.", "The Apothecary in the Old City wants it.", "Bring it to him."]),
    ]),
    h(24, RingOfLight, &[
        st(&[], &["Many Orenians have been locked up.", "Ask at the Keep in the Old City.", "Ask Gorbus the Guard whether he has a prisoner named Jinyan."]),
        st(&[Said("Gorbus the Guard", "Do you have a prisoner named Jinyan?")], &["You know where Jinyan is.", "His friend waits for news.", "Tell Aravind in the Old City."]),
    ]),
    h(25, RingOfLight, &[
        st(&[], &["The guard wants a paper. It does not have to be a real one.", "There is a forger in the Old City.", "Ask Dagis the Forger for a release order (25 gold) and bring it to Gorbus the Guard."]),
        st(&[Said("Dagis the Forger", "Jinyan.")], &["You have the paper.", "Go to Gorbus the Guard. Take 20 gold with you.", "Give him the order and then the 20 gold. Do not say where the order comes from: he would tear it up."]),
    ]),
    h(27, RingOfLight, &[
        st(&[], &["Things that shall not be seen are hidden below the streets.", "Search the sewers for thieves and their crates.", "Beat the thieves by the crates, take the chunk of salt there and tell Pedrog in the Old City."]),
        st(&[Item("Chunk of Salt")], &["You have your proof.", "Pedrog waits in the Old City.", "Tell him about the salt."]),
    ]),
    h(28, BothRings, &[
        st(&[], &["All wells of the city end in the same place.", "Search the sewers.", "The Rag Doll lies deep down in the sewers, where the bacites are. Bring it to the Weeping Butcher in the Old City."]),
        st(&[Item("Rag Doll")], &["You have the doll.", "The Weeping Butcher is in the Old City.", "Bring it to the butcher."]),
    ]),
    h(29, Siege, &[
        st(&[], &["The knight is still in the city.", "Sir Horum guards the bridge over the canal in the Marketplace.", "Kill Sir Horum of Roak at the bridge, then go back to the Lord of Logaros."]),
    ]),
    h(30, Siege, &[
        st(&[], &["Follow her, but do not crowd her.", "Adeslani walks ahead and waits for you at each corner.", "Stay a few steps behind her. Kill the soldiers who come at the plaza. When she stops at the house, talk to her."]),
    ]),
    h(31, Never, &[
        st(&[], &["The answer is not in this land.", "Look in Orenia, in the caverns of Wolong.", "Hear the ghost of Tiandi in the caverns to the end."]),
        st(&[Flag("caverns_mq_talked_to_tiandi")], &["You know what the Khosani never learned.", "The Keeper of Lore waits in Saanavarh. You come back there when the story leaves Orenia.", "Ask him about the rings, then tell him about Tiandi's ghost. He is also glad of Rhukha's sword and helm, from the caverns of Wolong and the forest of Liangshan."]),
    ]),
    h(32, Siege, &[
        st(&[], &["It is in the palace, where Flece looked for Yago.", "The amulet lies on the third floor.", "Bring the amulet to Drego at the harbour. If Drego is gone, ask Carcela there about him."]),
        st(&[Item("Yon's Amulet")], &["You have the amulet.", "Drego is at the harbour.", "Bring it to him. If Drego is gone, ask Carcela there about him."]),
    ]),
    h(33, Never, &[
        st(&[], &[
            "The book itself fell from Murod; eight pages are missing.",
            "Look where the war has been: Iona, the swamp of Ikaemos, the city and the sewers of Lenele. One page is a gift for help against Haenul, and Galienne had one.",
            "With six pages go through the forests until you meet Gesualdo. He sells the seventh for 500,000 gold.",
        ]),
        st(&[Flag("nhuvasarim_mq_bought_page7")], &[
            "The last page is on its way to you.",
            "The next time you are stopped on the road, it will be Mortankas.",
            "Beat Mortankas, take his page and look for Gesualdo in the forest again. Pages that nobody has identified do not count: use the skill Appraise.",
        ]),
    ]),
    h(34, Never, &[
        st(&[], &["It was last blown below a great city.", "Search the sewers of Lenele, now, in the snow.", "The horn lies deep down among the gargoyles. Identify it with the skill Appraise and bring it to Saato in Saanavarh."]),
        st(&[Item("Hunting Horn#Horn of Vadagar")], &["You have the horn.", "Saato waits in Saanavarh.", "Identify it with the skill Appraise and bring it to Saato."]),
    ]),
    h(35, LastDemon, &[
        st(&[], &["He means something quite ordinary: you smoke it.", "Look in the palace of Lenele.", "Take the pipe from the palace, where Sornehan's knights are, and bring it to Uhika."]),
        st(&[Item("Pipe")], &["You have what Uhika means.", "Uhika waits in Saanavarh.", "Bring the pipe to Uhika."]),
    ]),
    h(36, LastDemon, &[
        st(&[], &["It gets you food, if you are patient.", "Look by the water, outside Lenele.", "Take the fishing pole in the Outskirts of Lenele and bring it to Uhika."]),
        st(&[Item("Fishing Pole")], &["You have what Uhika means.", "Uhika waits in Saanavarh.", "Bring the fishing pole to Uhika."]),
    ]),
    h(37, LastDemon, &[
        st(&[], &["Sailors look through it.", "Look by the water, outside Lenele.", "Take the spyglass in the Outskirts of Lenele, at the far end, and bring it to Uhika."]),
        st(&[Item("Spyglass")], &["You have what Uhika means.", "Uhika waits in Saanavarh.", "Bring the spyglass to Uhika."]),
    ]),
    h(38, LastDemon, &[
        st(&[], &["It is played on a board.", "Look in the palace of Lenele.", "Take the chess piece from the palace and bring it to Uhika."]),
        st(&[Item("Chess Piece")], &["You have what Uhika means.", "Uhika waits in Saanavarh.", "Bring the chess piece to Uhika."]),
    ]),
    h(39, LastDemon, &[
        st(&[], &["It smells good.", "Look in the palace of Lenele.", "Take the perfume from the palace and bring it to Uhika."]),
        st(&[Item("Perfume")], &["You have what Uhika means.", "Uhika waits in Saanavarh.", "Bring the perfume to Uhika."]),
    ]),
    h(40, Never, &[
        st(&[], &["Someone in Saanavarh knows his crown.", "Ask among the craftsmen of the Khosani.", "Talk with Uligo the Artisan about the King of Talas to the end."]),
        st(&[Flag("talas_talked_to_uligo")], &["The king must hear this.", "He walks in the forests near Lenele.", "Go into the forest until you meet him again, and tell him what the Khosani said."]),
        st(&[Flag("kingtalas_mq_talked_to_king")], &["The king is on his way.", "He goes to Saanavarh.", "Look for the King of Talas in Saanavarh. If he is not there yet, come back after you have caught more of the demons."]),
    ]),
    h(41, Murod, &[
        st(&[], &[
            "There are four of them: green, red, grey and blue. The green one was the first.",
            "The red one is in the caverns of Wolong, the grey one in the forest of Liangshan. Tathal, who wanders in the desert of Orenia, has the blue one.",
            "Tathal gives his scale for Sister Bilan's scroll. Give the scales to Gongji in the Jade Temple: he shows himself only after Murod's death, and only until you leave. See him before you go with Qifeng.",
        ]),
        st(&[All(&[Item("Green Dragon Scale"), Item("Red Dragon Scale"), Item("Gray Dragon Scale"), Item("Blue Dragon Scale")])], &["You have all four.", "Gongji in the Jade Temple wants them.", "He shows himself only after Murod's death, and only until you leave. See him before you go with Qifeng."]),
    ]),
    h(42, Murod, &[
        st(&[], &["Two things belong at two graves.", "The graveyard is in the forest of Liangshan.", "Speak with the quiet Oni at the graveyard and leave the coin and the locket there."]),
        st(&[Flag("liangshan_mq_placed_coin_locket")], &["The coin and the locket are where they belong.", "Someone in Wolong should know.", "Tell Fangyin."]),
    ]),
    h(43, Murod, &[
        st(&[], &["The spirits keep it in their forest.", "Search Liangshan to its farthest corner.", "Beat the Oni there, take the hat and bring it to Longyue in Wolong."]),
        st(&[Item("Longyue's Hat")], &["You have the hat.", "Longyue is in Wolong.", "Bring it to Longyue."]),
    ]),
    h(44, Never, &[
        st(&[], &["Look for a page that seems to be empty.", "It lies in a forest of Orenia.", "Take the blank parchment in Liangshan and bring it to Ilaru in Saanavarh."]),
        st(&[Item("Blank Parchment")], &["You have the page that seems to be empty.", "Ilaru waits in Saanavarh.", "Bring it to Ilaru."]),
        st(&[Flag("khosanistrng_mq_need_mirror")], &["The writing shows only in one mirror.", "The mirror is on Iona, after the demon has come there.", "Take the mirror from the dead who hold the monastery and identify it with the skill Appraise. Mirrors found elsewhere are not the right one. Bring it to Ilaru."]),
        st(&[All(&[Flag("khosanistrng_mq_need_mirror"), Item("Mirror#Dakhanim Mirror")])], &["You have the right mirror.", "Identify it with the skill Appraise.", "Bring it to Ilaru in Saanavarh."]),
        st(&[Flag("khosanistrng_mq_gave_mirror")], &["All three are in the snowy mountains.", "Travel on the map through the mountains and let yourself be stopped, by day and by night.", "Skull, heart and gallbladder lie each at another of these places. Search each place to its end. Then bring all three to Ilaru."]),
        st(&[All(&[Flag("khosanistrng_mq_gave_mirror"), Item("Huk Kinar's Skull"), Item("Udakar's Heart"), Item("Bacite's Gallbladder")])], &["You have all three.", "Ilaru waits in Saanavarh.", "Bring them to Ilaru."]),
    ]),
    h(45, Never, &[
        st(&[], &["He hides near Saanavarh.", "Travel through the snowy mountains until Haenul stops you.", "Beat Haenul, take the gemstone from him and bring it to Athodi. Do not miss it: he comes only once."]),
        st(&[Item("Eraekor Gemstone")], &["You have the gemstone.", "Athodi waits in Saanavarh.", "Bring it to Athodi."]),
    ]),
    h(46, Murod, &[
        st(&[], &["Do not open the box.", "The pit is in the caverns of Wolong.", "Speak with the ghost at the pit about Piaobo and throw the box in."]),
        st(&[Flag("caverns_mq_threw_box")], &["Someone has come home.", "Go to the village of Wolong.", "Look for Piaobo in Wolong and speak with her."]),
    ]),
    h(47, Never, &[
        st(&[], &["Keep the book. It has time.", "Its reader comes to Iona, but not before the war is over there.", "When you come back to Iona to face the demon, speak with Iodir the Heretic, ask what he is looking for and give him the book."]),
        st(&[Level(22)], &["The war on Iona is over. The reader is there now.", "Look for Iodir the Heretic on the island.", "Ask him what he is looking for and give him the book."]),
    ]),
    h(48, Murod, &[
        st(&[], &["A good joke would help him.", "A fisherman in Wolong knows many.", "Pay Ruidi the Fisherman 1,000 gold and listen to the very end."]),
        st(&[Flag("wolong_mq_need_bark")], &["What you need grows in a haunted forest.", "Ask the Guardian of the Shrine in Liangshan for bark from his tree.", "You get two pieces. Give one to Ahlang, whom you meet by day on the roads of Orenia. The cat takes the other, by night."]),
        st(&[Item("Tree Bark")], &["You have the bark.", "Travel the roads of Orenia by day until you meet Ahlang.", "Give one piece to Ahlang. A second one is for the cat, whom you meet by night."]),
    ]),
    h(49, Never, &[
        st(&[], &["Ask the gambler.", "Ivas is in the Old City.", "Ask Ivas the Gambler about the sailor's charm."]),
        st(&[Flag("lenele1b_mq_charm_gambler2")], &["It was sold.", "Gebbin has a shop in the Old City.", "Ask Gebbin the Pawnbroker about the earring."]),
        st(&[Flag("lenele1b_mq_charm_pawn3")], &["It was sold again.", "Agilo has a stall in the Marketplace.", "Ask Agilo the Merchant about the earring."]),
        st(&[Flag("lenele1aa_mq_charm_merchant4")], &["It was a present.", "Dama lives on Burcan's Island, in the Marketplace district.", "Ask Goodwife Dama about the earring."]),
        st(&[Flag("lenele1aa_mq_charm_mistress5")], &["It should be with a jeweller.", "Torras works in the Crown District.", "Ask Torras the Jeweler."]),
        st(&[Flag("lenele1ab_charm_jeweler6")], &["Follow the rat.", "Humbus works in the Crown District.", "Ask Humbus the Rat Catcher."]),
        st(&[Flag("lenele1ab_charm_ratcatch7")], &["It has left the country, and so will you.", "Chengdai was taken to the Tower of Eleh.", "Ask Chengdai among the slaves of Eleh."]),
        st(&[Flag("eleh_mq_charm_chengdai8")], &["His brother has it.", "Likai is a soldier in Wolong. He is there after the village is free.", "Tell Likai that you need it for your prophecy."]),
        st(&[Flag("wolong_mq_charm_likai9"), Item("Durgan's Earring")], &["The charm goes home.", "Durgan is still near the docks, even after all that happened to Lenele.", "Give the charm to Durgan in the Outskirts of Lenele."]),
    ]),
    h(50, Never, &[
        st(&[], &["She lives in the woods.", "Travel through the forests near Lenele until you meet her. Others live there too: leave and try again.", "Ask the Crone of Savheo to lift the curse and what she wants for it."]),
        st(&[Flag("crone_mq_need_rose")], &["The Khosani should know about this rose.", "Go back to Saanavarh.", "Tell Elioma what the crone said and ask what happened to the rose."]),
        st(&[Flag("unhide_stone_rose")], &["The rose is made of stone, and so is almost everything where it lies.", "Search the palace of Ikaemos.", "Take the Stone Rose in the lower chambers and bring it to the crone in the forest."]),
        st(&[Item("Stone Rose")], &["You have the rose.", "The crone lives in the forest.", "Travel through the forests near Lenele until you meet her, and give it to her."]),
        st(&[Flag("crone_mq_gave_rose")], &["See whether she kept her word.", "Go to Saanavarh.", "Speak with Elioma."]),
    ]),
    h(51, Never, &[
        st(&[], &["The girl waits for you in a ruined city.", "Search Lenele.", "Speak with Luleva in the city and ask her to come."]),
        st(&[Flag("luvela_found")], &["She will not come, but she has an answer.", "Go back to Saanavarh.", "Tell Athana what Luleva said."]),
    ]),
    h(52, Never, &[
        st(&[], &["Three small carvings are missing.", "One is in the palace of Lenele, one in the sewers, one in the swamp of Ikaemos.", "Umakil is by the throne in the palace, Dehilos in the sewers among gargoyles, Muhul in the swamp among golems. Bring all three to Kiva in Saanavarh."]),
        st(&[All(&[Item("Umakil Carving"), Item("Dehilos Carving"), Item("Muhul Carving")])], &["You have all three carvings.", "Kiva waits in Saanavarh.", "Bring them to Kiva."]),
    ]),
    h(53, BothRings, &[
        st(&[], &["He is a man of faith now.", "Go to the Temple of Urath in Lenele.", "Ask Amas the Theologian whether he has a sister, and tell him her story."]),
        st(&[Flag("templeint_mq_got_necklace")], &["You carry something for her.", "Go back to Iona.", "Give Sister Miala the necklace."]),
    ]),
    h(54, BothRings, &[
        st(&[], &["Look where ships land.", "Go to the docks in the Outskirts of Lenele, after you have found the Ring of Light.", "Find the Muthavi Captain there and tell him about Sister Qelah."]),
        st(&[Flag("got_ring_of_light")], &["Look where ships land.", "Go to the docks in the Outskirts of Lenele. The ship is there now.", "Find the Muthavi Captain and tell him about Sister Qelah."]),
        st(&[Flag("lenele1d_mq_talked_to_captain")], &["The captain keeps his word.", "Go back to Iona.", "Qelah is gone; speak with Sister Llio."]),
    ]),
    h(55, Murod, &[
        st(&[], &["He has gone far, across the sea.", "Wait until the story brings you to Orenia. Then travel through the desert.", "When you meet Tathal the Wanderer, ask whether he knows Bilan and give him the scroll."]),
        st(&[Flag("act2_done")], &["You are across the sea, where he went.", "Travel through the desert of Orenia until you meet him.", "Ask Tathal the Wanderer whether he knows Bilan and give him the scroll."]),
    ]),
    h(56, BothRings, &[
        st(&[], &["The axe lies among the dead.", "Search the catacombs of Iona.", "Take the Axe of Ikus there, identify it with the skill Appraise, or Wid does not know it, and bring it to him."]),
        st(&[Item("Axe#Axe of Ikus")], &["You have the axe.", "Wid does not know it before it has its name.", "Identify it with the skill Appraise and bring it to him."]),
    ]),
    h(57, BothRings, &[
        st(&[], &[
            "One lies below a city, one among the dead, one in a holy place.",
            "Green: the sewers of Lenele. Red: the catacombs of Iona. Blue: the Temple of Urath.",
            "The blue one lies in the temple near Gemmed the Almsgiver. Bring all three to Varyssa in the Old City.",
        ]),
        st(&[All(&[Item("Green Glass Shard"), Item("Red Glass Shard"), Item("Blue Glass Shard")])], &["You have all three.", "Varyssa is in the Old City.", "Bring them to Varyssa."]),
    ]),
    h(58, Murod, &[
        st(&[], &[
            "The soldiers threw the parts away in three places.",
            "The head is in Wolong itself, the legs are in the caverns, the arms in the forest of Liangshan.",
            "The head lies at the edge of the village, near Anzhi and the hunter. Bring the parts to Caishi, one by one if you like, and ask at the end how the statue is coming.",
        ]),
        st(&[Item("Head"), Item("Left Arm"), Item("Right Arm"), Item("Left Leg"), Item("Right Leg")], &["You carry a part of the statue.", "Caishi takes the parts one by one.", "Bring it to Caishi in Wolong. The head is in the village, the legs are in the caverns, the arms in the forest of Liangshan."]),
        st(&[All(&[Flag("return_head"), Flag("return_arm1"), Flag("return_arm2"), Flag("return_leg1"), Flag("return_leg2")])], &["All parts are back.", "The sculptor works on it.", "Ask Caishi in Wolong how the statue is coming."]),
    ]),
    h(59, BothRings, &[
        st(&[], &["He hunts in the open country.", "Travel over the grassland near Lenele until you meet Lord Korel.", "Ask him about the sword. If you say yes to his condition you must fight him. Take the sword to Jarl in the Marketplace."]),
        st(&[Item("Jarl's Sword")], &["You have the sword.", "Jarl is in the Marketplace.", "Bring it to Jarl."]),
    ]),
    h(60, BothRings, &[
        st(&[], &["They wait in the open country.", "Travel over the grassland near Lenele until you meet Zane.", "Talk or fight, but get the bow, and bring it to Ragneli at the docks."]),
        st(&[Item("Zane's Bow")], &["You have the bow.", "Ragneli is at the docks.", "Bring it to Ragneli."]),
    ]),
    h(61, BothRings, &[
        st(&[], &["He lost it in the woods.", "Travel through the forest near Lenele at night.", "Beat the dead who walk there, take the lute and bring it to Torva in the Marketplace. He is very generous."]),
        st(&[Item("Torva's Lute")], &["You have the lute.", "Torva is in the Marketplace.", "Bring it to Torva. He is very generous."]),
    ]),
    h(62, BothRings, &[
        st(&[], &["Thieves live below the streets.", "Look for Cerval in the sewers of Lenele.", "Talk to Cerval and beat him. Bring the silk to Mercer in the Marketplace."]),
        st(&[Item("Silk Garments")], &["You have the silk.", "Mercer is in the Marketplace.", "Bring it to Mercer."]),
    ]),
    h(63, BothRings, &[
        st(&[], &["Hear what the servants say.", "Dali and Brissa in the palace have their own ideas about who did it.", "Speak with both. Then ask Iar the Brewer on Burcan's Island when he last saw the lord."]),
        st(&[Said("Iar the Brewer", "When was the last time you saw Lord Ilion?")], &["The brewer is not the one.", "Speak with Brissa in the palace again, and with Evien, the lord's servant.", "Then tell Captain Tor at the Keep in the Old City about the brewer, about Evien and about the evidence."]),
        st(&[Flag("ivane_unhide_news")], &["Now the guard is at work.", "Ask Lady Ivane for news, then the captain.", "Ask Captain Tor how the investigation goes, and bring the answer to Lady Ivane."]),
        st(&[Flag("ivane_unhide_evien")], &["The captain has his man.", "The lady does not know it yet.", "Go to Lady Ivane in the palace and tell her."]),
    ]),
    h(64, Never, &[st(&[], &["Iven only wants to talk. There is nothing more to find here; the journal lets go of it by itself when the story moves on."])]),
    h(65, BothRings, &[
        st(&[], &["Stolen things end up below the streets.", "Search the sewers of Lenele.", "Take the signet ring from the bacites' end of the sewers and bring it to Pomporo in the Crown District."]),
        st(&[Item("Signet Ring")], &["You have the ring.", "Pomporo is in the Crown District.", "Bring it to Pomporo."]),
    ]),
    h(66, Murod, &[
        st(&[], &["The first gift comes from a nest.", "Travel the roads of Orenia by night.", "Take the Sparrow's Egg from the rokhuls you meet there and give it to Nandi."]),
        st(&[Item("Sparrow's Egg")], &["You have the first gift.", "Nandi waits in Wolong.", "Give the Sparrow's Egg to Nandi."]),
        st(&[Flag("wolong_mq_need_ghimaadi_plant")], &["The second gift is something to wear.", "Travel the roads of Orenia by day.", "Take Ghimaadi's Cloak from the Oni you meet there and give it to Nandi."]),
        st(&[All(&[Flag("wolong_mq_need_ghimaadi_plant"), Item("Ghimaadi's Cloak")])], &["You have the second gift.", "Nandi waits in Wolong.", "Give Ghimaadi's Cloak to Nandi."]),
        st(&[Flag("wolong_mq_gave_ghimaadi_plant")], &["The third gift is a flower with a bad name.", "Search the forest of Liangshan.", "Take Bane's Kiss from among the Oni and give it to Nandi."]),
        st(&[All(&[Flag("wolong_mq_gave_ghimaadi_plant"), Item("Bane's Kiss")])], &["You have the third gift.", "Nandi waits in Wolong.", "Give Bane's Kiss to Nandi."]),
    ]),
    h(67, BothRings, &[
        st(&[], &["What he lost is not in the palace.", "Search the swamp of Ikaemos.", "The necklace lies at the edge of the swamp, guarded by imps and gargoyles. Bring it to Munorus in the upper level of the palace."]),
        st(&[Item("Vaesura's Necklace")], &["You have the necklace.", "Munorus is in the upper level of the palace of Ikaemos.", "Bring it to him."]),
    ]),
    h(68, BothRings, &[
        st(&[], &["Somebody at court decides about plays.", "Speak with the Master of Revels in the palace.", "Ask him what the players have to do."]),
        st(&[Flag("lpalaceint_mq_need_lanterns")], &["He wants six lanterns of a special kind.", "Krys the Lantern Maker works in the Marketplace.", "Krys needs the blood of six gargoyles. They live in Ikaemos and do not always leave some. Then bring the lanterns to the Master of Revels."]),
        st(&[Flag("lenele1aa_mq_gave_blood"), Item("Stonefire Lanterns")], &["The lanterns are ready.", "The palace waits for them.", "Give them to the Master of Revels."]),
        st(&[Flag("lpalaceint_mq_gave_lanterns")], &["The players should hear it.", "Go to the Crown District.", "Speak with Torvel."]),
    ]),
    h(69, BothRings, &[
        st(&[], &["Beggars hear a lot.", "Ask Madog the Beggar in the Marketplace.", "Pay Madog and tell Jerve in the Temple of Urath what he says. Then come back to Madog: he always knows a little more."]),
        st(&[Flag("templeint_need_urath_feather")], &["Something has been stolen, and it is far away by now.", "Madog has heard where. The thieves went to Iona.", "Take the feather in the monastery of Iona, high up, and bring it to Jerve."]),
        st(&[Item("Urath Feather")], &["You have what was stolen.", "It belongs to the Temple of Urath in Lenele.", "Bring the feather to Jerve."]),
    ]),
    h(70, Never, &[st(&[], &["The buyer lives in a mountain.", "Go to Saanavarh.", "Offer the seeds to Elarh the Merchant. Ask for 2,000 and turn down 500 and 750. Take 1,000 when it is offered: whoever wants still more gets less."])]),
    h(71, Never, &[
        st(&[], &["Ask the one who sold them.", "Go to the Outskirts of Lenele.", "Pyrtin is hiding there. Ask why the seeds do not grow."]),
        st(&[Flag("lenele_mq_need_aahur_dust")], &["You need the dust.", "Go to Iona, after the demon has come there.", "Take the Dust of Aahur in the monastery, where liches guard it, and bring it to Elarh in Saanavarh."]),
        st(&[Item("Dust of Aahur")], &["You have the dust.", "Elarh is in Saanavarh.", "Bring it to Elarh."]),
    ]),
    h(72, RingOfLight, &[st(&[], &["The sword goes to his nephew.", "Earis is in Lenele.", "Give the sword to Earis in the Marketplace."])]),
    h(73, BothRings, &[
        st(&[], &["Books are sold in Lenele.", "Bibrus the Bookseller has a stall in the Marketplace.", "Buy volume 28 from him for 200 gold. Do not tell him whom it is for. Bring it to Zefnat."]),
        st(&[Item("Volume 28")], &["You have the book.", "Zefnat is in the Crown District.", "Bring it to Zefnat."]),
        st(&[Flag("lenele_mq_need_volume67")], &["One more book, and monks do not sell theirs.", "Look on Iona.", "Volume 67 stands on one of the bookshelves of the monastery. Take it and bring it to Zefnat in the Crown District."]),
        st(&[All(&[Flag("lenele_mq_need_volume67"), Item("Volume 67")])], &["You have the second book.", "Zefnat is in the Crown District.", "Bring it to Zefnat."]),
    ]),
    h(75, BothRings, &[
        st(&[], &["Something troubles the girl.", "Sama is in the orchard of the monastery.", "Offer your help and swear to keep her secret. Then she gives you the book."]),
        st(&[Flag("ionaext_mq_sama_book")], &["You have a book that must go back unseen.", "Brother Morhan stands at the door of the library. Brother Eamon wants the book too.", "Give it to Morhan and say you found it in the orchard: that keeps her secret. Eamon pays 200 gold, but it betrays her. Then speak with Sama."]),
        st(&[Flag("ionaext_mq_gave_to_morhan"), Flag("ionaext_mq_gave_to_eamon")], &["The book is where it is now.", "Sama waits in the orchard of the monastery.", "Speak with her."]),
    ]),
];

/// A topic's name without the brackets and quotes of the tables: `"Yes."#2` is `Yes.#2`.
fn same_topic(heard: &str, name: &str) -> bool {
    heard.bytes().filter(|b| !b"\"{}".contains(b)).eq(name.bytes())
}
fn base(who_key: &str) -> &str {
    who_key.split('#').next().unwrap_or("").trim()
}

pub(super) fn said(h: &Heard, who: &str, topic: &str) -> bool {
    base(&h.who_key).eq_ignore_ascii_case(who) && same_topic(&h.topic, topic)
}
fn seen(book: &Book, w: When) -> bool {
    let q = |id| book.quests.iter().find(|q| q.id == id);
    match w {
        Flag(name) => book.flags.contains(&name),
        Item(name) => book.items.contains(&name),
        Had(id) => q(id).is_some(),
        Done(id) => q(id).is_some_and(|q| q.state == QuestState::Done),
        Been(name) => book.places.iter().any(|p| super::guide::clean(&p.name) == name),
        Level(l) => book.places.iter().any(|p| p.level == l),
        Said(who, topic) => book.heard.iter().any(|h| said(h, who, topic)),
        All(all) => all.iter().all(|w| seen(book, *w)),
    }
}
fn reached(book: &Book, when: &[When]) -> bool {
    when.iter().any(|w| seen(book, *w))
}

/// Said with the first hint of a quest that does not wait for ever. It names nothing the journal has not named.
fn haste(book: &Book, until: Until) -> &'static str {
    let main = |id| book.quests.iter().any(|q| q.id == id);
    match until {
        Never => "",
        RingOfLight if main(1) => " Do it before you take the Ring of Light: after that it is too late.",
        BothRings if main(3) && main(4) => " Do it before you hold both the Ring of Stone and the Ring of Fire: after that it is too late.",
        Murod if main(6) => " Do it before you face the emperor: after that it is too late.",
        LastDemon if main(18) => " Do it before you come back for the last of the four rings: after that it is too late.",
        _ => " Do not wait too long: the story moves on without it.",
    }
}
fn own(say: &[&str]) -> Vec<String> {
    say.iter().map(|s| String::from(*s)).collect()
}

/// The hints for an open quest at the point where the party stands.
pub fn steps(book: &Book, quest: i32) -> Vec<String> {
    if let Some(p) = STORY.iter().rev().find(|p| p.quests.contains(&quest) && reached(book, p.when)) {
        return own(p.say);
    }
    let Some(help) = HELP.iter().find(|h| h.quest == quest) else { return Vec::new() };
    let Some(now) = help.at.iter().rev().find(|s| s.when.is_empty() || reached(book, s.when)) else { return Vec::new() };
    let mut out = own(now.say);
    if let Some(first) = out.first_mut() {
        *first = format!("{first}{}", haste(book, help.until));
    }
    out
}

/// Where the main story goes on.
pub struct Next {
    /// The quest it belongs to. None: no open quest speaks of it.
    pub quest: Option<i32>,
    /// What can be done as well.
    pub also: Vec<i32>,
    pub steps: Vec<String>,
}
/// The last point of the story that is reached, whatever was left out before it. At a fork: the way the party is on, then the one that is further along.
pub fn next(book: &Book) -> Option<Next> {
    let is_open = |q: &i32| book.quests.iter().any(|b| b.id == *q && b.state == QuestState::Open);
    let last = STORY.iter().rev().find(|p| p.way != Way::Wait && reached(book, p.when))?;
    let Way::Fork(_) = last.way else {
        return Some(Next { quest: last.quests.iter().copied().find(is_open), also: Vec::new(), steps: own(last.say) });
    };
    let here = book.places.iter().find(|p| p.level == book.here).map_or("", |p| p.name.as_str());
    let mut ways: Vec<((bool, bool, usize), &Point)> = Vec::new();
    for (i, first) in STORY.iter().enumerate().filter(|(i, p)| p.way == last.way && STORY[..*i].iter().all(|o| o.way != p.way || o.quests != p.quests)) {
        let mine = STORY[i..].iter().filter(|p| p.way == last.way && p.quests == first.quests);
        let Some((n, now)) = mine.enumerate().filter(|(_, p)| reached(book, p.when)).last() else { continue };
        if !now.say.is_empty() {
            let there = TOWARD.iter().any(|(q, word)| now.quests.contains(q) && here.contains(word));
            ways.push(((!there, !now.quests.iter().any(is_open), usize::MAX - n), now));
        }
    }
    ways.sort_by_key(|w| w.0);
    let quest = |p: &Point| p.quests.iter().copied().find(is_open);
    let first = ways.first()?.1;
    Some(Next { quest: quest(first), also: ways[1..].iter().filter_map(|w| quest(w.1)).collect(), steps: own(first.say) })
}

fn signs() -> impl Iterator<Item = When> {
    let all = STORY.iter().flat_map(|p| p.when).chain(HELP.iter().flat_map(|h| h.at).flat_map(|s| s.when));
    all.flat_map(|w| if let All(more) = w { *more } else { core::slice::from_ref(w) }).copied()
}
/// The flags and the items a sign asks for, each once: what the game's side has to look up.
pub fn asks() -> (Vec<&'static str>, Vec<&'static str>) {
    let (mut flags, mut items): (Vec<_>, Vec<_>) = (Vec::new(), Vec::new());
    for w in signs() {
        match w {
            Flag(n) => flags.push(n),
            Item(n) => items.push(n),
            _ => {}
        }
    }
    for l in [&mut flags, &mut items] {
        l.sort_unstable();
        l.dedup();
    }
    (flags, items)
}
/// A journal text that is no longer true: a later part of the quest has happened, but the journal stands where a talk was left out.
pub fn behind(q: &Quest) -> bool {
    q.reached > q.stage
}
/// Every topic a station waits for: for checking them against the tables.
#[cfg(test)]
pub(super) fn all_said() -> Vec<(&'static str, &'static str)> {
    signs().filter_map(|w| if let Said(a, b) = w { Some((a, b)) } else { None }).collect()
}

#[cfg(test)]
mod tests {
    use super::super::model::{Line, Place};
    use super::*;
    use alloc::vec;

    fn quest(id: i32) -> Quest {
        Quest { id, name: format!("Invented {id}"), main: id < 20, state: QuestState::Open, text: String::new(), stage: 0, reached: 0 }
    }
    /// A book with these open quests and flags.
    fn book(open: &[i32], flags: &[&'static str]) -> Book {
        Book { quests: open.iter().map(|q| quest(*q)).collect(), flags: flags.to_vec(), ..Book::default() }
    }
    fn been(b: &mut Book, level: i32, name: &str) {
        b.places.push(Place { level, name: name.into() });
        b.here = level;
    }
    fn hear(b: &mut Book, who: &str, topic: &str) {
        b.heard.push(Heard {
            who: String::new(), who_key: who.into(), level: 0, place: String::new(), script: String::new(), topic: topic.into(), question: String::new(),
            lines: vec![Line { who: String::new(), text: "Invented.".into() }], opens: vec![], closes: vec![], inferred: false,
        });
    }
    fn lead(b: &Book) -> (Option<i32>, String) {
        next(b).map(|n| (n.quest, n.steps.concat())).unwrap()
    }

    #[test]
    fn a_step_done_is_not_told_again() {
        let mut b = book(&[24], &[]);
        let first = steps(&b, 24);
        assert!(first[2].contains("Gorbus"));
        hear(&mut b, "Gorbus the Guard#npc7", "\"Do you have a prisoner named Jinyan?\"");
        let then = steps(&b, 24);
        assert!(then[2].contains("Aravind") && !then.concat().contains("Gorbus"));
        // another topic, another speaker
        let mut b = book(&[24], &[]);
        hear(&mut b, "Gorbus", "\"Do you have a prisoner named Jinyan?\"");
        hear(&mut b, "Gorbus the Guard", "\"Do you have a prisoner?\"");
        assert_eq!(steps(&b, 24), first);
    }
    /// A later sign counts although the ones before it are missing: in every list, the last one alone is enough.
    #[test]
    fn a_talk_left_out_does_not_hold_the_hints_back() {
        // the key and the spheres were never spoken of
        let (q, s) = lead(&book(&[1, 3, 4, 6], &["got_ring_of_darkness", "got_ring_of_light"]));
        assert!(q == Some(1) && s.contains("Speak to Yago"));
        // of nine owners only the last
        assert!(steps(&book(&[49], &["eleh_mq_charm_chengdai8"]), 49).concat().contains("Likai"));
        for p in HELP {
            for s in p.at.iter().filter(|s| !s.when.is_empty()) {
                let mut b = book(&[p.quest], &[]);
                show(&mut b, s.when[0]);
                assert!(steps(&b, p.quest)[1..] == own(s.say)[1..], "{}: {}", p.quest, s.say[0]);
            }
        }
        for p in STORY.iter().filter(|p| p.way == Way::On) {
            let mut b = book(p.quests, &[]);
            show(&mut b, p.when[0]);
            assert_eq!(next(&b).unwrap().steps, own(p.say));
        }
    }
    /// Makes one sign true.
    fn show(b: &mut Book, w: When) {
        match w {
            Flag(n) => b.flags.push(n),
            Item(n) => b.items.push(n),
            Said(who, topic) => hear(b, who, topic),
            Had(id) => b.quests.extend((!b.quests.iter().any(|q| q.id == id)).then(|| quest(id))),
            Done(id) => b.quests.push(Quest { state: QuestState::Done, ..quest(id) }),
            Been(n) => been(b, 99, n),
            Level(l) => been(b, l, "Invented"),
            All(all) => all.iter().for_each(|w| show(b, *w)),
        }
    }
    /// The square before the palace and the way below it are not the palace; its versions are.
    #[test]
    fn a_place_counts_by_its_whole_name() {
        let at = |name: &str| {
            let mut b = book(&[0], &["lenele1c_flag_found_flece"]);
            been(&mut b, 1, name);
            lead(&b).1
        };
        assert_eq!(at("Lenele Palace Plaza"), at("Nowhere"));
        assert!(at("Lenele Palace Aqueduct").contains("aqueduct"));
        assert!(at("Lenele Palace#Act 2").contains("Flece goes alone"));
        let mut b = book(&[0], &["masad_barb"]);
        been(&mut b, 4, "World Map");
        assert!(lead(&b).1.contains("out of the village"));
    }
    #[test]
    fn where_next_never_waits() {
        // both can only wait: the one between them leads
        let b = book(&[10, 11, 12], &["got_ring_of_water"]);
        assert_eq!(lead(&b).0, Some(11));
        assert!(steps(&b, 10).concat().contains("last of the four"));
        let b = book(&[10, 12], &["got_ring_of_water", "got_ring_of_wind"]);
        assert_eq!(lead(&b).0, Some(12));
        let b = book(&[6], &["got_ring_of_fire", "got_ring_of_stone"]);
        assert!(lead(&b).0 == Some(6) && lead(&b).1.contains("Lenele") && !lead(&b).1.contains("need the rings"));
        for p in STORY.iter().filter(|p| p.way == Way::Wait) {
            assert!(STORY.iter().all(|o| o.way == Way::Wait || o.say != p.say));
        }
        // nothing but what waits: no advice
        assert!(next(&book(&[13, 19], &[])).is_none() && next(&Book::default()).is_none());
    }
    #[test]
    fn at_a_fork_the_way_the_party_is_on() {
        let base = ["got_ring_of_light", "found_jekhar"];
        let mut b = book(&[3, 4, 6], &base);
        let n = next(&b).unwrap();
        assert!(n.quest == Some(4) && n.also == [3]);
        // further along with the other
        b.flags.push("got_map_quest");
        let n = next(&b).unwrap();
        assert!(n.quest == Some(3) && n.also == [4]);
        // but the place counts more, however far the other is
        b.flags.push("ikaemos_main_door");
        assert_eq!(lead(&b).0, Some(3));
        been(&mut b, 23, "City of the Khosani");
        assert_eq!(lead(&b).0, Some(4));
        // one is done: only the other is left, wherever the party stands
        b.flags.push("got_ring_of_fire");
        b.quests.remove(1);
        let n = next(&b).unwrap();
        assert!(n.quest == Some(3) && n.also.is_empty());
        // the demons in the other order
        let b = book(&[15, 18], &["khosani_st_got_light_and_stone", "trapped_titus"]);
        assert!(lead(&b).0 == Some(15) && lead(&b).1.contains("Luminar"));
        let b = book(&[18], &["khosani_st_got_light_and_stone", "trapped_titus", "trapped_luminar"]);
        assert!(lead(&b).0 == Some(18) && lead(&b).1.contains("Guardian"));
    }
    #[test]
    fn the_story_goes_on_without_an_open_quest() {
        let (q, s) = lead(&book(&[], &["got_ring_of_forest", "tiger_dead", "ghost_dead", "got_ring_of_jade"]));
        assert!(q.is_none() && s.contains("Qifeng"));
        // the quest of the step is over: it is not named
        let mut b = book(&[10], &["got_ring_of_forest"]);
        assert_eq!(lead(&b).0, Some(10));
        b.quests[0].state = QuestState::Done;
        assert!(lead(&b).0.is_none());
    }
    /// Written otherwise a topic could never be found.
    #[test]
    fn topics_stand_without_quotes_and_brackets() {
        assert!(!all_said().is_empty());
        for (who, topic) in all_said() {
            assert!(!who.contains('#') && !topic.contains(['"', '{', '}']), "{who}, {topic}");
        }
        let (flags, items) = asks();
        assert!(flags.len() > 80 && items.len() > 40 && flags.contains(&"ball1_used") && flags.windows(2).all(|w| w[0] < w[1]));
    }
    /// The warning speaks of a ring only if the journal has.
    #[test]
    fn a_closing_window_is_told_without_a_spoiler() {
        let mut b = book(&[28], &[]);
        let s = steps(&b, 28);
        assert!(s[0].contains("Do not wait too long") && !s[0].contains("Ring"));
        b.quests.extend([quest(3), quest(4)]);
        assert!(steps(&b, 28)[0].contains("Ring of Stone"));
        assert!(!steps(&book(&[31], &[]), 31)[0].contains("wait too long"));
    }
    #[test]
    fn every_quest_has_help_of_up_to_three_short_steps() {
        // 20, 26 and 74 can never be begun
        for id in (0..76).filter(|i| ![20, 26, 74].contains(i)) {
            assert_eq!(HELP.iter().filter(|h| h.quest == id).count(), (id > 19) as usize, "{id}");
            assert!(id > 19 || STORY.iter().any(|p| p.quests.contains(&id)), "{id}");
        }
        for say in STORY.iter().filter(|p| !matches!(p.way, Way::Fork(_)) || !p.say.is_empty()).map(|p| p.say).chain(HELP.iter().flat_map(|h| h.at).map(|s| s.say)) {
            assert!((1..=3).contains(&say.len()));
            assert!(say.iter().all(|t| t.len() <= 330 && t.is_ascii()), "{}", say[0]);
        }
        for h in HELP {
            assert!(h.at[0].when.is_empty() && h.at[1..].iter().all(|s| !s.when.is_empty()), "{}", h.quest);
        }
        assert!(steps(&Book::default(), 999).is_empty());
    }
}
