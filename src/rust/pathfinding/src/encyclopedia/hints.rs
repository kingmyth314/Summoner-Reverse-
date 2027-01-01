//! Steps of help for the quests, in our own words (round 23, src/rust/notes/r23-guide.md, which names the source of every one). Not in the original.
//!
//! A quest has stations. The one that counts is the last whose sign the book shows, so nothing is told that is done already.
//! A station has up to three hints: the direction; the person or place; the exact thing to do. A hint may name what the player has not met yet,
//! but only what this step needs. What could not be proved from the tables or the level scripts is left out.
use super::model::{Book, Heard, QuestState};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// A sign that a station is reached.
#[derive(Clone, Copy)]
enum When {
    /// The journal's text is at least this one of the table (from 0).
    Stage(usize),
    /// This speaker (without the "#..." mark) was asked this topic (as in the table, without quotes and brackets).
    Said(&'static str, &'static str),
    /// The quest stands in the journal, or did once.
    Had(i32),
    Done(i32),
    /// The place of this name was visited.
    Been(&'static str),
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

struct Station {
    /// Any one of them; none: the start.
    when: &'static [When],
    say: &'static [&'static str],
}
struct Help {
    quest: i32,
    until: Until,
    /// Stations it shares with others, before its own.
    shared: &'static [Station],
    at: &'static [Station],
}
const fn st(when: &'static [When], say: &'static [&'static str]) -> Station {
    Station { when, say }
}
const fn h(quest: i32, until: Until, at: &'static [Station]) -> Help {
    Help { quest, until, shared: &[], at }
}
/// The quests for the four demons go the same way first.
const fn demon(quest: i32, until: Until, at: &'static [Station]) -> Help {
    Help { quest, until, shared: RINGS_4, at }
}
use Until::*;

const RINGS_4: &[Station] = &[
    st(&[], &["Return to the people who made the first rings.", "They live in Saanavarh; ask at their gate.", "Speak with the Guardian of the Stone Portal until he sends you on, then with the Ulsadana in the Council Chamber."]),
    st(&[Stage(1)], &["The Guardian has let you in: their queen decides.", "The Ulsadana sits in the Council Chamber.", "Tell her how you were deceived and follow her talk to the end, until she sends you for the scrolls."]),
    st(&[Stage(2)], &["The scrolls were stolen long ago, and you have visited the thieves' home.", "Travel to Iona.", "Look for Yago on the island and hear him out. He knows where the scrolls are now."]),
    st(&[Stage(3)], &["The scrolls are in Lenele, but not all four of you can go.", "Joseph and Flece wait outside; Jekhar and Rosalind go on through the city to the palace.", "Fight Sornehan and Galienne in the palace. You can only leave with the scrolls."]),
    st(&[Stage(4)], &["You have what Saanavarh asked for.", "Bring the scrolls to the Khosani.", "Talk with the Ulsadana and give her the scrolls. You get the Ring of Fire."]),
    st(&[Stage(5)], &["One demon is very near.", "Pyrul is shut up in the labyrinth of Saanavarh.", "Fight your way through the labyrinth to Pyrul's door. Beaten, he is caught in the Ring of Fire; go back to the Guardian of the Stone Portal afterwards."]),
];

const HELP: &[Help] = &[
    // ---- the main story ----
    h(0, Never, &[
        st(&[], &["The village is lost. Leave it by the river.", "Speak to Nath, then cross the bridge to the mill: the miller has a boat.", "One strong soldier guards the way to the boat. Beat him, take the boat and walk to Lenele on the map."]),
        st(&[Been("Lenele Outskirts"), Been("Lenele Marketplace")], &["Yago said he would be in Lenele. Someone in the city knows you.", "Go to the Marketplace.", "Walk about the Marketplace until Jekhar speaks to you."]),
        st(&[Stage(1), Said("Jekhar", "Hail")], &["Yago lives in the royal palace now.", "Walk on from the Marketplace toward the palace. The guards will not let you in.", "Go up to the palace gate all the same: Flece finds you there and knows another way."]),
        st(&[Stage(2)], &["There is a way into the palace from below.", "Enter the sewers by the grate in the Marketplace. It opens now that Flece is with you.", "Talk to the brass golems who still work: they open the gates for you."]),
        st(&[Stage(3)], &["The gates A1 and B1 are never open at the same time.", "In solo mode one of the two can go through a gate while the other stays behind with the golem.", "Ask the golems of the rooms A and B for their gates and go on to room C. A golem there opens A1 and B1 together. The way to the palace lies behind."]),
        st(&[Been("Lenele Palace Aqueduct")], &["The palace is close. Something still bars the way.", "Broken golems and an iron one guard the aqueduct.", "Beat the golems of the aqueduct and go on into the palace."]),
        st(&[Been("Lenele Palace"), Stage(4)], &["Flece goes alone. The guards must not see her.", "Yago's rooms are on the third floor. Wait until a guard looks away, then pass behind him.", "A servant's clothes calm the guards of the lower floors, but those above still bar her way. If you are caught you only start again."]),
    ]),
    h(1, Never, &[
        st(&[], &["The ring is on an island.", "Iona lies east of Lenele. Travel to its monastery.", "Go up to Abbot Laurent. When you come near him, Rosalind joins you."]),
        st(&[Stage(1)], &["The way down begins with a key.", "Brother Ovaard guards the Crypt of Kings.", "Ask Brother Ovaard for the key to the crypt."]),
        st(&[Stage(2)], &["You have the key; the door does not look like one.", "Go to the minor library, where the novices learn.", "One of the bookcases there is the door. Open it with the key and go down."]),
        st(&[Stage(3), Said("Sir Erthgi of Iona", "Unravel the enchantment?")], &["Two dark spheres stand on pedestals in the catacombs.", "Both spheres must be lit.", "Use both spheres, then walk to the great door with the skull: it opens. Heal first, Sir Carados waits behind it."]),
        st(&[Stage(4)], &["You have the ring. Someone wants to see it.", "Go back to Lenele and to the palace.", "Speak to Yago in the palace."]),
    ]),
    h(2, Never, &[st(&[], &["You are expected.", "The king waits in the throne room of the palace.", "Walk up to King Bellias and hear him, the queen and the prince."])]),
    h(3, Never, &[
        st(&[], &["Ask the wise men first.", "The monastery of Iona lies east of Lenele.", "Speak to Abbot Laurent."]),
        st(&[Stage(1)], &["Bring home what you have learned.", "Take the Ring of Light first; then the court of Lenele can help with the others.", "At the audience in the palace, ask Queen Galienne about the Ring of Stone."]),
        st(&[Stage(2)], &["Tancred lives in the Old City.", "His house is locked. One of his men has the key.", "Get the key from Starvus the Skulk in the Old City, go in and ask Mahri the Crooked for a map."]),
        st(&[Stage(3)], &["The apothecary goes to the swamp for his plants.", "His shop is in the Old City, near the bridge to Burcan's Island.", "Ask the Apothecary for a map of the swamp and buy it for 10 gold."]),
        st(&[Stage(4)], &["Now you can find the swamp.", "Ikaemos lies in the south-east of Medeva. Cross the swamp to the palace.", "In the upper level of the palace stands a statue with four slots for daggers. One dagger is on that floor, three are in the lower chambers. With all four in place the way to the king opens."]),
    ]),
    h(4, Never, &[
        st(&[], &["Ask the wise men first.", "The monastery of Iona lies east of Lenele.", "Speak to Abbot Laurent."]),
        st(&[Stage(1)], &["Bring home what you have learned.", "Take the Ring of Light first; then the court of Lenele can help with the others.", "At the audience in the palace, ask Prince Sornehan about the Ring of Fire."]),
        st(&[Stage(2)], &["You need a token of friendship for the Khosani.", "It is kept in the Temple of Urath in Lenele.", "Ask the Hierophant for the Blade of Tarun."]),
        st(&[Stage(3)], &["The Khosani do not show their city to strangers. Let them find you.", "Travel in the hills until Khosani warriors stop you.", "Show them the dagger. If you meet others in the hills, leave and walk on there: they do not come every time."]),
        st(&[Stage(4)], &["Their queen will hear you.", "Go to the Council Chamber of Saanavarh.", "Answer the Ulsadana and present your companions to her."]),
        st(&[Stage(5)], &["You must pass the Ordeal.", "The Guardian of the Stone Portal takes you to the labyrinth.", "Listen to the voice at each door. Do not step on the symbol in the first hall. Remember the runes and their numbers. Heal before the last test, a giant salamanka."]),
    ]),
    h(5, Never, &[
        st(&[], &["The woman in white is far away. The story will bring you to her.", "She leads the Society of the Jade Temple in Orenia.", "This settles itself when you speak with Aoqi in Wolong, much later."]),
        st(&[Been("Wolong")], &["You are in the right place.", "Aoqi comes to Wolong with her soldiers.", "Finish the healing in the caverns and speak with Aoqi afterwards."]),
    ]),
    h(6, Never, &[
        st(&[], &["First you need the rings.", "Follow the quests for the single rings.", "When you have all four, go back to Lenele."]),
        st(&[Stage(1)], &["Lenele is held by the enemy. Do not use the gate.", "Pedrog outside the walls shows you the way through the sewers.", "Go through the sewers to the Old City and into Tancred's house. Yago and the queen are there."]),
        st(&[Stage(2), Said("Yago", "Tell us what to do.#2")], &["The four of you part here.", "Joseph and Flece go to the Temple of Urath.", "Enter the temple and walk to the altar. Be ready for a hard fight."]),
    ]),
    h(7, Never, &[
        st(&[], &["Flece is alone and has lost her gear. Look for armour first.", "Speak with the slaves of the tower. One of them has seen Joseph.", "Jinghui, among the slaves, tells you where he is held."]),
        st(&[Stage(1)], &["His cell is at the very bottom, the key is at the very top.", "The Tomb Key lies on the highest floor, near the foreman's hut. The lift golem carries you.", "Take the key, ride down to the lowest floor and open the cell. Speak with Joseph until he comes along."]),
    ]),
    h(8, Never, &[
        st(&[], &["Healers live near a lake in the south.", "Travel from Eleh to the village of Wolong. Rosalind waits in the forest west of it.", "Find Rosalind there and speak with Sizhe, who is with her."]),
        st(&[Stage(1)], &[
            "All four things are in the village and the forest around it.",
            "The knife belongs to Gulan, the bowl to Minhe, the charcoal to Anzhi, who lost his box. Zhimin's bird can catch the carp.",
            "Peizhi gives you a fruit for Zhimin's bird. Anzhi's box lies in the forest near Rosalind and Sizhe. Ask Gulan and Minhe openly. Then bring all four to Sizhe.",
        ]),
        st(&[Stage(2)], &["Drink what Sizhe gives you and be quick.", "The caverns are on the far side of the village, up the platforms.", "Look for the plants in the caverns and use one of them. After that go on to the Pool of Wonders."]),
        st(&[Stage(3)], &[
            "The pool lies behind a maze of ice.",
            "Balis knows the way, but he wants something for it.",
            "Kill Azha the Archlich, give Balis his bone and let him lead you. Get the ring from Ngaru's Ghost, then step to the water.",
        ]),
    ]),
    h(9, Never, &[
        st(&[], &["The ring is where the lake dragon lives.", "Go deep into the caverns of Wolong, past the maze of ice.", "Speak with Ngaru's Ghost and tell him that you need the ring."]),
    ]),
    h(10, Never, &[
        st(&[], &["This ring comes last of the four.", "Look for the other three first.", "Heal Joseph's hand, then free Wolong. Jekhar knows more."]),
        st(&[Stage(1)], &["You are not strong enough yet.", "First the Ring of the Forest.", "Go to Liangshan, north-east of Wolong."]),
        st(&[Stage(2)], &["The emperor waits for you.", "Travel to the Jade Temple, close to the Tower of Eleh.", "Two of the riders guard it. Beat them, then go up to Murod. He fights twice, the second time in another shape. The ring is yours when he falls."]),
    ]),
    h(11, Never, &[st(&[], &["Someone you know has it.", "Free Wolong first and speak with Aoqi.", "Jekhar is in Wolong by day. Speak with him after Aoqi and he gives you the ring."])]),
    h(12, Never, &[
        st(&[], &["The one who knows about it is not here yet.", "Free Wolong from Pijian first.", "Then ask Jekhar in Wolong."]),
        st(&[Stage(1)], &["The forest of Liangshan is haunted.", "It lies east and a little north of Wolong. Look for the shrine behind the old village.", "Speak with the Guardian of the Shrine to the end, then defend the shrine: soldiers come in waves over the bridge, General Wentao last. Then speak with the Guardian again."]),
    ]),
    h(13, Never, &[
        st(&[], &["This is a goal for the whole journey.", "First the emperor, then the kingdom.", "Follow the other quests of the main story."]),
        st(&[Stage(2)], &["The throne is empty, but the demons are free.", "The rings of the Khosani can hold them.", "Follow the quests for the four demons."]),
    ]),
    h(14, Never, &[st(&[], &["The fight for Wolong has begun.", "Pijian stands with his soldiers in the village.", "Go down the main street to General Pijian. Let the soldiers of the Jade Temple fight beside you."])]),
    demon(15, LastDemon, &[
        st(&[Stage(6)], &["The demon of light sits where you found the ring of light.", "Travel to the monastery of Iona.", "Beat Luminar with the Ring of Light in your bag. Without the ring you cannot hurt him."]),
    ]),
    demon(16, LastDemon, &[
        st(&[Stage(6)], &["The demon of stone sits where you found the ring of stone.", "Travel to Ikaemos and go down into the palace.", "Beat Titus with the Ring of Stone in your bag."]),
    ]),
    demon(17, LastDemon, &[]),
    demon(18, Never, &[
        st(&[Stage(6)], &["The last ring needs time.", "Catch the demons of stone and light first.", "When both are caught, go back to Saanavarh: speak with the Ulsadana, then with the Guardian of the Stone Portal."]),
        st(&[Stage(7)], &["Now only the last demon is left.", "Go to the Temple of Urath in Lenele.", "Finish everything else before you enter: you cannot leave the temple until Machival is beaten."]),
    ]),
    h(19, Never, &[
        st(&[], &["First the last demon must be caught.", "He is in the Temple of Urath.", "When he is beaten you choose: go on to the forge below the temple, or walk back out. Each way ends the story differently."]),
    ]),
    // ---- side quests ----
    h(21, BothRings, &[
        st(&[], &["Hunt in the sewers.", "Every bacite there can leave a tail.", "Bring the tails to Merden in the Old City: 50 gold each, as often as you like. The journal never ticks this one off."]),
    ]),
    h(22, RingOfLight, &[
        st(&[], &["The thief has a shop.", "Speak to the Apothecary in the Old City.", "Ask the Apothecary for the eyes. He wants something in exchange."]),
        st(&[Had(23)], &["The Apothecary will trade.", "First bring him what he wants.", "See the quest The Salamanka's Tongue."]),
        st(&[Done(23)], &["You have what the beggar lost.", "He sits in the Old City.", "Give the bottle to the beggar with no eyes."]),
    ]),
    h(23, RingOfLight, &[
        st(&[], &["The beast lives outside the city.", "Walk in the hills west of Lenele on the map until you are stopped.", "Kill the Fire Salamanka there. It leaves its tongue; bring that to the Apothecary."]),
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
    ]),
    h(28, BothRings, &[
        st(&[], &["All wells of the city end in the same place.", "Search the sewers.", "The Rag Doll lies deep down in the sewers, where the bacites are. Bring it to the Weeping Butcher in the Old City."]),
    ]),
    h(29, Siege, &[
        st(&[], &["The knight is still in the city.", "Sir Horum guards the bridge over the canal in the Marketplace.", "Kill Sir Horum of Roak at the bridge, then go back to the Lord of Logaros."]),
    ]),
    h(30, Siege, &[
        st(&[], &["Follow her, but do not crowd her.", "Adeslani walks ahead and waits for you at each corner.", "Stay a few steps behind her. Kill the soldiers who come at the plaza. When she stops at the house, talk to her."]),
    ]),
    h(31, Never, &[
        st(&[], &["The answer is not in this land.", "Look in Orenia, in the caverns of Wolong.", "Hear the ghost of Tiandi in the caverns to the end."]),
        st(&[Said("Tiandi", "Your soldiers attacked?#1"), Stage(1)], &["You know what the Khosani never learned.", "The Keeper of Lore waits in Saanavarh. You come back there when the story leaves Orenia.", "Ask him about the rings, then tell him about Tiandi's ghost. He is also glad of Rhukha's sword and helm, from the caverns of Wolong and the forest of Liangshan."]),
    ]),
    h(32, Siege, &[
        st(&[], &["It is in the palace, where Flece looked for Yago.", "The amulet lies on the third floor.", "Bring the amulet to Drego at the harbour. If Drego is gone, ask Carcela there about him."]),
    ]),
    h(33, Never, &[
        st(&[], &[
            "The book itself fell from Murod; eight pages are missing.",
            "Look where the war has been: Iona, the swamp of Ikaemos, the city and the sewers of Lenele. One page is a gift for help against Haenul, and Galienne had one.",
            "With six pages go through the forests until you meet Gesualdo. He sells the seventh for 500,000 gold.",
        ]),
        st(&[Stage(1), Said("Gesualdo", "Pay 500,000 gold.")], &[
            "The last page is on its way to you.",
            "The next time you are stopped on the road, it will be Mortankas.",
            "Beat Mortankas, take his page and look for Gesualdo in the forest again. Pages that nobody has identified do not count: use the skill Appraise.",
        ]),
    ]),
    h(34, Never, &[
        st(&[], &["It was last blown below a great city.", "Search the sewers of Lenele, now, in the snow.", "The horn lies deep down among the gargoyles. Identify it with the skill Appraise and bring it to Saato in Saanavarh."]),
    ]),
    h(35, LastDemon, &[st(&[], &["He means something quite ordinary: you smoke it.", "Look in the palace of Lenele.", "Take the pipe from the palace, where Sornehan's knights are, and bring it to Uhika."])]),
    h(36, LastDemon, &[st(&[], &["It gets you food, if you are patient.", "Look by the water, outside Lenele.", "Take the fishing pole in the Outskirts of Lenele and bring it to Uhika."])]),
    h(37, LastDemon, &[st(&[], &["Sailors look through it.", "Look by the water, outside Lenele.", "Take the spyglass in the Outskirts of Lenele, at the far end, and bring it to Uhika."])]),
    h(38, LastDemon, &[st(&[], &["It is played on a board.", "Look in the palace of Lenele.", "Take the chess piece from the palace and bring it to Uhika."])]),
    h(39, LastDemon, &[st(&[], &["It smells good.", "Look in the palace of Lenele.", "Take the perfume from the palace and bring it to Uhika."])]),
    h(40, Never, &[
        st(&[], &["Someone in Saanavarh knows his crown.", "Ask among the craftsmen of the Khosani.", "Talk with Uligo the Artisan about the King of Talas to the end."]),
        st(&[Stage(1), Said("Uligo the Artisan", "What must the king do now?")], &["The king must hear this.", "He walks in the forests near Lenele.", "Go into the forest until you meet him again, and tell him what the Khosani said."]),
        st(&[Stage(2), Said("King of Talas", "Tell him what the Khosani said.")], &["The king is on his way.", "He goes to Saanavarh.", "Look for the King of Talas in Saanavarh. If he is not there yet, come back after you have caught more of the demons."]),
    ]),
    h(41, Murod, &[
        st(&[], &[
            "You have the green one. Three are left: red, grey and blue.",
            "The red one is in the caverns of Wolong, the grey one in the forest of Liangshan. Tathal, who wanders in the desert of Orenia, has the blue one.",
            "Tathal gives his scale for Sister Bilan's scroll. Give the scales to Gongji in the Jade Temple: he shows himself only after Murod's death, and only until you leave. See him before you go with Qifeng.",
        ]),
    ]),
    h(42, Murod, &[
        st(&[], &["Two things belong at two graves.", "The graveyard is in the forest of Liangshan.", "Speak with the quiet Oni at the graveyard and leave the coin and the locket there."]),
        st(&[Stage(1)], &["The coin and the locket are where they belong.", "Someone in Wolong should know.", "Tell Fangyin."]),
    ]),
    h(43, Murod, &[st(&[], &["The spirits keep it in their forest.", "Search Liangshan to its farthest corner.", "Beat the Oni there, take the hat and bring it to Longyue in Wolong."])]),
    h(44, Never, &[
        st(&[], &["Look for a page that seems to be empty.", "It lies in a forest of Orenia.", "Take the blank parchment in Liangshan and bring it to Ilaru in Saanavarh."]),
        st(&[Stage(1), Said("Ilaru the Priestess", "Give her the blank parchment.")], &["The writing shows only in one mirror.", "The mirror is on Iona, after the demon has come there.", "Take the mirror from the dead who hold the monastery and identify it with the skill Appraise. Mirrors found elsewhere are not the right one. Bring it to Ilaru."]),
        st(&[Stage(2), Said("Ilaru the Priestess", "Give her the mirror.")], &["All three are in the snowy mountains.", "Travel on the map through the mountains and let yourself be stopped, by day and by night.", "Skull, heart and gallbladder lie each at another of these places. Search each place to its end. Then bring all three to Ilaru."]),
    ]),
    h(45, Never, &[st(&[], &["He hides near Saanavarh.", "Travel through the snowy mountains until Haenul stops you.", "Beat Haenul, take the gemstone from him and bring it to Athodi. Do not miss it: he comes only once."])]),
    h(46, Murod, &[
        st(&[], &["Do not open the box.", "The pit is in the caverns of Wolong.", "Speak with the ghost at the pit about Piaobo and throw the box in."]),
        st(&[Stage(1), Said("Jade Temple Ghost", "Throw the box into the pit.")], &["Someone has come home.", "Go to the village of Wolong.", "Look for Piaobo in Wolong and speak with her."]),
    ]),
    h(47, Never, &[st(&[], &["Keep the book. It has time.", "Its reader comes to Iona, but not before the war is over there.", "When you come back to Iona to face the demon, speak with Iodir the Heretic, ask what he is looking for and give him the book."])]),
    h(48, Murod, &[
        st(&[], &["A good joke would help him.", "A fisherman in Wolong knows many.", "Pay Ruidi the Fisherman 1,000 gold and listen to the very end."]),
        st(&[Stage(1), Said("Ruidi the Fisherman", "How do we get the bark?")], &["What you need grows in a haunted forest.", "Ask the Guardian of the Shrine in Liangshan for bark from his tree.", "You get two pieces. Give one to Ahlang, whom you meet by day on the roads of Orenia. The cat takes the other, by night."]),
    ]),
    h(49, Never, &[
        st(&[], &["Ask the gambler.", "Ivas is in the Old City.", "Ask Ivas the Gambler about the sailor's charm."]),
        st(&[Stage(1)], &["It was sold.", "Gebbin has a shop in the Old City.", "Ask Gebbin the Pawnbroker about the earring."]),
        st(&[Stage(2)], &["It was sold again.", "Agilo has a stall in the Marketplace.", "Ask Agilo the Merchant about the earring."]),
        st(&[Stage(3)], &["It was a present.", "Dama lives on Burcan's Island, in the Marketplace district.", "Ask Goodwife Dama about the earring."]),
        st(&[Stage(4)], &["It should be with a jeweller.", "Torras works in the Crown District.", "Ask Torras the Jeweler."]),
        st(&[Stage(5)], &["Follow the rat.", "Humbus works in the Crown District.", "Ask Humbus the Rat Catcher."]),
        st(&[Stage(6)], &["It has left the country, and so will you.", "Chengdai was taken to the Tower of Eleh.", "Ask Chengdai among the slaves of Eleh."]),
        st(&[Stage(7)], &["His brother has it.", "Likai is a soldier in Wolong. He is there after the village is free.", "Tell Likai that you need it for your prophecy."]),
        st(&[Stage(8)], &["The charm goes home.", "Durgan is still near the docks, even after all that happened to Lenele.", "Give the charm to Durgan in the Outskirts of Lenele."]),
    ]),
    h(50, Never, &[
        st(&[], &["She lives in the woods.", "Travel through the forests near Lenele until you meet her. Others live there too: leave and try again.", "Ask the Crone of Savheo to lift the curse and what she wants for it."]),
        st(&[Stage(1), Said("Crone of Savheo", "What do you want?")], &["The Khosani should know about this rose.", "Go back to Saanavarh.", "Tell Elioma what the crone said and ask what happened to the rose."]),
        st(&[Said("Elioma the Priestess", "What happened to the rose?")], &["The rose is made of stone, and so is almost everything where it lies.", "Search the palace of Ikaemos.", "Take the Stone Rose in the lower chambers and bring it to the crone in the forest."]),
        st(&[Stage(2), Said("Crone of Savheo", "Give her the rose.")], &["See whether she kept her word.", "Go to Saanavarh.", "Speak with Elioma."]),
    ]),
    h(51, Never, &[
        st(&[], &["The girl waits for you in a ruined city.", "Search Lenele.", "Speak with Luleva in the city and ask her to come."]),
        st(&[Said("Luleva", "You must come with us.")], &["She will not come, but she has an answer.", "Go back to Saanavarh.", "Tell Athana what Luleva said."]),
    ]),
    h(52, Never, &[
        st(&[], &["Three small carvings are missing.", "One is in the palace of Lenele, one in the sewers, one in the swamp of Ikaemos.", "Umakil is by the throne in the palace, Dehilos in the sewers among gargoyles, Muhul in the swamp among golems. Bring all three to Kiva in Saanavarh."]),
    ]),
    h(53, BothRings, &[
        st(&[], &["He is a man of faith now.", "Go to the Temple of Urath in Lenele.", "Ask Amas the Theologian whether he has a sister, and tell him her story."]),
        st(&[Stage(1), Said("Amas the Theologian", "What can we do?")], &["You carry something for her.", "Go back to Iona.", "Give Sister Miala the necklace."]),
    ]),
    h(54, BothRings, &[
        st(&[], &["Look where ships land.", "Go to the docks in the Outskirts of Lenele, after you have found the Ring of Light.", "Find the Muthavi Captain there and tell him about Sister Qelah."]),
        st(&[Stage(1), Said("Muthavi Captain", "Tell him about Sister Qelah.")], &["The captain keeps his word.", "Go back to Iona.", "Qelah is gone; speak with Sister Llio."]),
    ]),
    h(55, Murod, &[st(&[], &["He has gone far, across the sea.", "Wait until the story brings you to Orenia. Then travel through the desert.", "When you meet Tathal the Wanderer, ask whether he knows Bilan and give him the scroll."])]),
    h(56, BothRings, &[st(&[], &["The axe lies among the dead.", "Search the catacombs of Iona.", "Take the Axe of Ikus there, identify it with the skill Appraise, or Wid does not know it, and bring it to him."])]),
    h(57, BothRings, &[
        st(&[], &[
            "One lies below a city, one among the dead, one in a holy place.",
            "Green: the sewers of Lenele. Red: the catacombs of Iona. Blue: the Temple of Urath.",
            "The blue one lies in the temple near Gemmed the Almsgiver. Bring all three to Varyssa in the Old City.",
        ]),
    ]),
    h(58, Murod, &[
        st(&[], &[
            "The soldiers threw the parts away in three places.",
            "The head is in Wolong itself, the legs are in the caverns, the arms in the forest of Liangshan.",
            "The head lies at the edge of the village, near Anzhi and the hunter. Bring the parts to Caishi, one by one if you like, and ask at the end how the statue is coming.",
        ]),
    ]),
    h(59, BothRings, &[st(&[], &["He hunts in the open country.", "Travel over the grassland near Lenele until you meet Lord Korel.", "Ask him about the sword. If you say yes to his condition you must fight him. Take the sword to Jarl in the Marketplace."])]),
    h(60, BothRings, &[st(&[], &["They wait in the open country.", "Travel over the grassland near Lenele until you meet Zane.", "Talk or fight, but get the bow, and bring it to Ragneli at the docks."])]),
    h(61, BothRings, &[st(&[], &["He lost it in the woods.", "Travel through the forest near Lenele at night.", "Beat the dead who walk there, take the lute and bring it to Torva in the Marketplace. He is very generous."])]),
    h(62, BothRings, &[st(&[], &["Thieves live below the streets.", "Look for Cerval in the sewers of Lenele.", "Talk to Cerval and beat him. Bring the silk to Mercer in the Marketplace."])]),
    h(63, BothRings, &[
        st(&[], &["Hear what the servants say.", "Dali and Brissa in the palace have their own ideas about who did it.", "Speak with both. Then ask Iar the Brewer on Burcan's Island when he last saw the lord."]),
        st(&[Said("Iar the Brewer", "When was the last time you saw Lord Ilion?")], &["The brewer is not the one.", "Speak with Brissa in the palace again, and with Evien, the lord's servant.", "Then tell Captain Tor at the Keep in the Old City about the brewer, about Evien and about the evidence."]),
        st(&[Said("Captain Tor", "There is evidence pointing to others in this case!")], &["Now the guard is at work.", "Ask Lady Ivane for news, then the captain.", "Ask Captain Tor how the investigation goes, and bring the answer to Lady Ivane."]),
        st(&[Said("Captain Tor", "How does the investigation go?")], &["The captain has his man.", "The lady does not know it yet.", "Go to Lady Ivane in the palace and tell her."]),
    ]),
    h(64, Never, &[st(&[], &["Iven only wants to talk. There is nothing more to find here; the journal lets go of it by itself when the story moves on."])]),
    h(65, BothRings, &[st(&[], &["Stolen things end up below the streets.", "Search the sewers of Lenele.", "Take the signet ring from the bacites' end of the sewers and bring it to Pomporo in the Crown District."])]),
    h(66, Murod, &[
        st(&[], &["The first gift comes from a nest.", "Travel the roads of Orenia by night.", "Take the Sparrow's Egg from the rokhuls you meet there and give it to Nandi."]),
        st(&[Said("Nandi", "Give her the 'Sparrow's Egg.'")], &["The second gift is something to wear.", "Travel the roads of Orenia by day.", "Take Ghimaadi's Cloak from the Oni you meet there and give it to Nandi."]),
        st(&[Said("Nandi", "Give her the 'Ghimaadi's Cloak.'")], &["The third gift is a flower with a bad name.", "Search the forest of Liangshan.", "Take Bane's Kiss from among the Oni and give it to Nandi."]),
    ]),
    h(67, BothRings, &[st(&[], &["What he lost is not in the palace.", "Search the swamp of Ikaemos.", "The necklace lies at the edge of the swamp, guarded by imps and gargoyles. Bring it to Munorus in the upper level of the palace."])]),
    h(68, BothRings, &[
        st(&[], &["Somebody at court decides about plays.", "Speak with the Master of Revels in the palace.", "Ask him what the players have to do."]),
        st(&[Said("Master of Revels", "What do they have to do?")], &["He wants six lanterns of a special kind.", "Krys the Lantern Maker works in the Marketplace.", "Krys needs the blood of six gargoyles. They live in Ikaemos and do not always leave some. Then bring the lanterns to the Master of Revels."]),
        st(&[Said("Krys the Lantern Maker", "I have six drams of gargoyle blood.")], &["The lanterns are ready.", "The palace waits for them.", "Give them to the Master of Revels."]),
        st(&[Said("Master of Revels", "I have the Stonefire Lanterns!")], &["The players should hear it.", "Go to the Crown District.", "Speak with Torvel."]),
    ]),
    h(69, BothRings, &[
        st(&[], &["Beggars hear a lot.", "Ask Madog the Beggar in the Marketplace.", "Pay Madog and tell Jerve in the Temple of Urath what he says. Then come back to Madog: he always knows a little more."]),
        st(&[Said("Jerve the Elder", "Why do you think that?")], &["Something has been stolen, and it is far away by now.", "Madog has heard where. The thieves went to Iona.", "Take the feather in the monastery of Iona, high up, and bring it to Jerve."]),
    ]),
    h(70, Never, &[st(&[], &["The buyer lives in a mountain.", "Go to Saanavarh.", "Offer the seeds to Elarh the Merchant. Ask for 2,000 and turn down 500 and 750. Take 1,000 when it is offered: whoever wants still more gets less."])]),
    h(71, Never, &[
        st(&[], &["Ask the one who sold them.", "Go to the Outskirts of Lenele.", "Pyrtin is hiding there. Ask why the seeds do not grow."]),
        st(&[Said("Pyrtin", "Why not?")], &["You need the dust.", "Go to Iona, after the demon has come there.", "Take the Dust of Aahur in the monastery, where liches guard it, and bring it to Elarh in Saanavarh."]),
    ]),
    h(72, RingOfLight, &[st(&[], &["The sword goes to his nephew.", "Earis is in Lenele.", "Give the sword to Earis in the Marketplace."])]),
    h(73, BothRings, &[
        st(&[], &["Books are sold in Lenele.", "Bibrus the Bookseller has a stall in the Marketplace.", "Buy volume 28 from him for 200 gold. Do not tell him whom it is for. Bring it to Zefnat."]),
        st(&[Said("Zefnat the Scholar", "I have your book!")], &["One more book, and monks do not sell theirs.", "Look on Iona.", "Volume 67 stands on one of the bookshelves of the monastery. Take it and bring it to Zefnat in the Crown District."]),
    ]),
    h(75, BothRings, &[
        st(&[], &["Something troubles the girl.", "Sama is in the orchard of the monastery.", "Offer your help and swear to keep her secret. Then she gives you the book."]),
        st(&[Said("Novice Sama", "Yes."), Said("Novice Sama", "I swear.")], &["You have a book that must go back unseen.", "Brother Morhan stands at the door of the library. Brother Eamon wants the book too.", "Give it to Morhan and say you found it in the orchard: that keeps her secret. Eamon pays 200 gold, but it betrays her. Then speak with Sama."]),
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
fn seen(book: &Book, quest: i32, w: When) -> bool {
    let q = |id| book.quests.iter().find(|q| q.id == id);
    match w {
        Stage(n) => q(quest).is_some_and(|q| q.stage >= n),
        Had(id) => q(id).is_some(),
        Done(id) => q(id).is_some_and(|q| q.state == QuestState::Done),
        Been(name) => book.places.iter().any(|p| super::guide::clean(&p.name) == name),
        Said(who, topic) => book.heard.iter().any(|h| said(h, who, topic)),
    }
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

/// The hints for an open quest at the point where the party stands.
pub fn steps(book: &Book, quest: i32) -> Vec<String> {
    let Some(help) = HELP.iter().find(|h| h.quest == quest) else { return Vec::new() };
    let Some(now) = help.shared.iter().chain(help.at).rev().find(|s| s.when.is_empty() || s.when.iter().any(|w| seen(book, quest, *w))) else { return Vec::new() };
    let mut out: Vec<String> = now.say.iter().filter(|s| !s.is_empty()).map(|s| String::from(*s)).collect();
    // the demons are the story itself: they do not go away
    if quest >= 20 {
        if let Some(first) = out.first_mut() {
            *first = format!("{first}{}", haste(book, help.until));
        }
    }
    out
}
/// Every topic a station waits for, with its quest: for checking them against the tables.
#[cfg(test)]
pub(super) fn all_said() -> Vec<(i32, &'static str, &'static str)> {
    HELP.iter().flat_map(|h| h.shared.iter().chain(h.at).flat_map(move |s| s.when.iter().filter_map(move |w| if let Said(a, b) = w { Some((h.quest, *a, *b)) } else { None }))).collect()
}

#[cfg(test)]
mod tests {
    use super::super::model::{Line, Quest};
    use super::*;
    use alloc::vec;

    fn book(id: i32, stage: usize) -> Book {
        Book { quests: vec![Quest { id, name: "Invented".into(), main: id < 20, state: QuestState::Open, text: String::new(), stage }], ..Book::default() }
    }
    fn hear(b: &mut Book, who: &str, topic: &str) {
        b.heard.push(Heard {
            who: String::new(), who_key: who.into(), level: 0, place: String::new(), script: String::new(), topic: topic.into(), question: String::new(),
            lines: vec![Line { who: String::new(), text: "Invented.".into() }], opens: vec![], closes: vec![], inferred: false,
        });
    }

    #[test]
    fn a_step_done_is_not_told_again() {
        let mut b = book(24, 0);
        let first = steps(&b, 24);
        assert!(first[2].contains("Gorbus"));
        hear(&mut b, "Gorbus the Guard#npc7", "\"Do you have a prisoner named Jinyan?\"");
        let then = steps(&b, 24);
        assert!(then[2].contains("Aravind") && !then.concat().contains("Gorbus"));
        // another topic, another speaker
        let mut b = book(24, 0);
        hear(&mut b, "Gorbus", "\"Do you have a prisoner named Jinyan?\"");
        hear(&mut b, "Gorbus the Guard", "\"Do you have a prisoner?\"");
        assert_eq!(steps(&b, 24), first);
    }
    #[test]
    fn the_journal_moves_the_hint_on() {
        let texts: Vec<_> = (0..5).map(|s| steps(&book(1, s), 1)).collect();
        assert!(texts.windows(2).all(|w| w[0] != w[1]));
        // a text the table does not have stays with the last
        assert_eq!(steps(&book(1, 9), 1), texts[4]);
        // the four demons share their way
        assert_eq!(steps(&book(15, 2), 15), steps(&book(18, 2), 18));
        assert_ne!(steps(&book(15, 6), 15), steps(&book(16, 6), 16));
    }
    /// The square before the palace and the way below it are not the palace.
    #[test]
    fn a_place_counts_by_its_whole_name() {
        let at = |name: &str| {
            let mut b = book(0, 2);
            b.places.push(super::super::model::Place { level: 1, name: name.into() });
            steps(&b, 0)
        };
        assert_eq!(at("Lenele Palace Plaza"), steps(&book(0, 2), 0));
        assert!(at("Lenele Palace Aqueduct")[1].contains("aqueduct"));
        assert!(at("Lenele Palace#Act 2")[0].contains("alone"));
    }
    /// Written otherwise a topic could never be found.
    #[test]
    fn topics_stand_without_quotes_and_brackets() {
        assert!(all_said().len() > 30);
        for (quest, who, topic) in all_said() {
            assert!(!who.contains('#') && !topic.contains(['"', '{', '}']), "{quest}: {who}, {topic}");
        }
    }
    /// The warning speaks of a ring only if the journal has.
    #[test]
    fn a_closing_window_is_told_without_a_spoiler() {
        let mut b = book(28, 0);
        let s = steps(&b, 28);
        assert!(s[0].contains("Do not wait too long") && !s[0].contains("Ring"));
        for id in [3, 4] {
            b.quests.extend(book(id, 0).quests);
        }
        assert!(steps(&b, 28)[0].contains("Ring of Stone"));
        assert!(!steps(&book(31, 0), 31)[0].contains("wait too long"));
    }
    #[test]
    fn every_quest_has_help_of_up_to_three_short_steps() {
        // 20, 26 and 74 can never be begun
        for id in (0..76).filter(|i| ![20, 26, 74].contains(i)) {
            assert_eq!(HELP.iter().filter(|h| h.quest == id).count(), 1, "{id}");
        }
        for s in HELP.iter().flat_map(|h| h.shared.iter().chain(h.at)) {
            assert!((1..=3).contains(&s.say.len()));
            assert!(s.say.iter().all(|t| t.len() <= 330 && t.is_ascii()), "{}", s.say[0]);
        }
        for h in HELP {
            assert!(h.shared.iter().chain(h.at).next().unwrap().when.is_empty(), "{} has no start", h.quest);
        }
        assert!(steps(&Book::default(), 999).is_empty());
    }
}
