//! What the people of the game talk about, and how to find it in what they say (round 23, src/rust/notes/r23-guide.md). Not in the original.
//!
//! The list holds names only, no text of the game. It is for the English texts; in another language nothing is found and the part Lore stays empty.
//! `Finder` goes through a text once. Where names overlap the longest one counts: "Order of Iona" is not the island.
use alloc::vec::Vec;

pub struct Subject {
    pub key: &'static str,
    /// What it is, only where that gives nothing away. Empty: nothing.
    pub kind: &'static str,
    /// Its names, the best title first. The title is the first of them that was really heard.
    /// A name that begins with a small letter is also found with a capital. `script:name` counts only where the script's name begins so.
    pub names: &'static [&'static str],
}
const fn s(key: &'static str, kind: &'static str, names: &'static [&'static str]) -> Subject {
    Subject { key, kind, names }
}

/// Longer phrases that hold a name but are not about it: oaths, titles, other things with that name.
const NOT_THESE: &[&str] = &[
    "Sweet Laharah", "praise Laharah", "curse Laharah", "may Laharah", "Laharah help", "Laharah curse", "Laharah take", "Laharah confound", "Laharah starve", "Laharah eat", "Laharah's apprentice", "Laharah herself", "then Laharah", "praise Urath", "praise be to Urath", "Urath be praised", "Urath help", "for the love of Urath",
    "by the blood of Urath", "by the sword of Urath", "by the wings of Urath", "in the name of Urath", "thank Urath", "for Laharah's sake", "for Urath's sake",
    "by the helm of Galerus", "all Creation", "Lord of All Creation", "Flece of Lenele", "Rosalind of Iona", "Erthgi of Iona", "City of Twilight", "Joseph of Ciran", "Nath of Masad", "Knights & Rennies", "Prince of Lions", "Chaos and discord",
];

pub const SUBJECTS: &[Subject] = &[
    // gods, and how the world came about
    s("ghuval", "a god", &["Ghuval"]),
    s("urath", "a god", &["Urath"]),
    s("laharah", "a goddess", &["Laharah"]),
    s("amasido", "a god", &["Amasido"]),
    s("vadagar", "a god", &["Vadagar"]),
    s("ikaemos-god", "a god", &["god of the river", "river god"]),
    s("iona", "", &["Iona"]),
    s("creation", "", &["Creation"]),
    s("aosi", "a language", &["Aosi", "divine words"]),
    s("araenugeth", "a war", &["Araenugeth", "War of the Gods"]),
    s("chaos", "an age", &["Chaos of Ten Thousand Years", "the Chaos", "Chaos"]),
    s("second-chaos", "", &["Second Chaos"]),
    s("flood", "", &["the Flood", "Flood"]),
    s("heaven", "", &["Kingdom of Heaven", "Heaven"]),
    s("dead", "", &["Kingdom of the Dead"]),
    s("city-of-gods", "a city", &["City of Gods", "Ilaosi"]),
    s("glass-cities", "", &["cities of glass", "glass cities"]),
    s("eternal-rite", "", &["Eternal Rite", "the Rite", "Rite"]),
    s("synod", "", &["Synod of Dumari", "Synod"]),
    s("forge", "", &["Forge of Urath"]),
    s("jade-dragon", "", &["dragon of jade", "jade dragon"]),
    s("dragon-lake", "a dragon", &["Dragon of the Lake", "Dragon of Sorrows"]),
    s("dragon-forest", "a dragon", &["Dragon of the Forest", "Dai"]),
    // the summoner and the rings
    s("summoner", "", &["Summoner", "Summoners", "Sahugani", "the Mark"]),
    s("one-hand", "", &["One-Hand"]),
    s("prophecy", "", &["the prophecy", "prophecy of the Jade Temple", "Jade Temple's prophecy", "prophecy"]),
    s("rings", "", &["rings of summoning", "dragon rings", "rings of the Sahugani", "eight rings", "four rings"]),
    s("ring-darkness", "a ring", &["Ring of Darkness"]),
    s("ring-light", "a ring", &["Ring of Light"]),
    s("ring-stone", "a ring", &["Ring of Stone", "ring of stone"]),
    s("ring-fire", "a ring", &["Ring of Fire"]),
    s("ring-water", "a ring", &["Ring of Water"]),
    s("ring-winds", "a ring", &["Ring of the Four Winds", "Ring of Four Winds"]),
    s("ring-forest", "a ring", &["Ring of the Forest"]),
    s("ring-jade", "a ring", &["Ring of Jade"]),
    s("blade-tarun", "", &["Blade of Tarun"]),
    s("demons", "", &["the four demons", "four demons", "the demons"]),
    s("dragons", "", &["the four dragons", "four dragons"]),
    s("pyrul", "", &["Pyrul", "Demon of Fire"]),
    s("titus", "", &["Titus", "Demon of Stone"]),
    s("luminar", "", &["Luminar", "Demon of Light"]),
    s("machival", "", &["Machival", "Demon of Darkness"]),
    s("four-riders", "", &["Four Riders", "four horsemen"]),
    // peoples and clans
    s("khosani", "a people", &["Khosani"]),
    s("sudani", "a people", &["Sudani"]),
    s("orenians", "a people", &["Orenians", "Orenian", "Rennies", "Rennie"]),
    s("medevans", "a people", &["Medevans"]),
    s("ghimaadi", "a people", &["Ghimaadi"]),
    s("munari", "a people", &["Munari"]),
    s("iomani", "a people", &["Iomani"]),
    s("muthavi", "a people", &["Muthavi"]),
    s("galadians", "islands", &["Galadian archipelago", "Galadian Archipelago", "Galadians"]),
    s("oni", "", &["the Oni", "Oni"]),
    s("clans", "", &["thirteen clans", "Gathering of the Thirteen"]),
    s("rhunari", "a clan", &["Rhunari"]),
    s("omori", "a clan", &["Omori"]),
    s("husofi", "a clan", &["Husofi"]),
    s("conquest", "", &["Medevan Conquest", "the Conquest"]),
    // orders and circles
    s("order-iona", "an order", &["Order of Iona", "Knights of Iona", "monks of Iona", "Iona's monks", "monk of Iona", "ionaext:our Order", "ionaext:the Order"]),
    s("temple-urath", "", &["Temple of Urath", "High Temple of Urath", "High Temple", "priests of Urath", "templeint:our Order", "lenele1c:our Order", "Order of Urath"]),
    s("hierophant", "", &["the Hierophant", "Hierophant", "Heirophant"]),
    s("jade-temple", "", &["Society of the Jade Temple", "the Jade Temple", "Jade Temple"]),
    s("nhuvasarim", "", &["Nhuvasarim", "Nhuvarsarim"]),
    s("dakhanim", "", &["Dakhanim"]),
    s("gatherers", "", &["the Gatherers", "Gatherers"]),
    s("heresies", "", &["Gahnic Heresy", "Iohnan Heresy", "Solirian Crusade", "Tome of Gahnis"]),
    s("ulsadana", "", &["the Ulsadana", "Ulsadana", "Council of Elders"]),
    // realms and places
    s("medeva", "a kingdom", &["Medeva"]),
    s("orenia", "", &["Orenia"]),
    s("lenele", "a city", &["Lenele"]),
    s("old-city", "", &["the Old City", "Old City"]),
    s("the-keep", "", &["the Keep"]),
    s("avrum", "", &["Avrum Market", "Avrum"]),
    s("burcan", "", &["Burcan's Island", "Burcan"]),
    s("darhu", "a river", &["Darhu River", "Darhu river", "Darhu"]),
    s("khadim", "a sea", &["Sea of Khadim", "Khadim"]),
    s("masad", "a village", &["Masad"]),
    s("ciran", "", &["Ciran"]),
    s("naedo", "", &["Naedo's Hill", "Falconeye"]),
    s("great-library", "", &["Great Library", "ionaext:the Library"]),
    s("crypt", "", &["Crypt of Kings"]),
    s("catacombs", "", &["the catacombs", "catacombs"]),
    s("saanavarh", "", &["Saanavarh", "Mountain of the Wise"]),
    s("ikaemos", "", &["Ikaemos", "Priest-Kings"]),
    s("eleh", "", &["Tower of Eleh", "Eleh"]),
    s("wolong", "a village", &["Wolong"]),
    s("lake-sorrows", "a lake", &["Lake of Sorrows"]),
    s("liangshan", "", &["Liangshan"]),
    s("shangao", "", &["Shangao"]),
    s("talas", "a kingdom", &["Talas"]),
    s("drowned-city", "", &["Drowned City", "Teos"]),
    s("khosani-cities", "", &["Umakil", "Dehilos", "Muhul", "Ohmedilosi"]),
    s("nine-sparrows", "a battle", &["Battle of Nine Sparrows"]),
    // people of whom others speak
    s("murod", "", &["Murod", "the Usurper"]),
    s("gaodi", "", &["Gaodi II", "Gaodi"]),
    s("first-emperor", "", &["the First Emperor", "First Emperor"]),
    s("king-west", "", &["King of the West"]),
    s("bellias", "", &["Bellias"]),
    s("galienne", "", &["Galienne"]),
    s("sornehan", "", &["Sornehan", "Sorenhan"]),
    s("tarhimun", "", &["Tarhimun"]),
    s("yon", "", &["Prince Yon", "Yon"]),
    s("perin", "", &["Perin"]),
    s("galerus", "", &["Galerus"]),
    s("kharig", "", &["Kharig"]),
    s("alquin", "", &["Alquin"]),
    s("yago", "", &["Yago"]),
    s("tancred", "", &["Tancred"]),
    s("laurent", "", &["Abbot Laurent", "Laurent"]),
    s("ursanne", "", &["Ursanne"]),
    s("carados", "", &["Carados"]),
    s("joseph", "", &["Joseph"]),
    s("flece", "", &["Flece"]),
    s("rosalind", "", &["Rosalind"]),
    s("jekhar", "", &["Jekhar"]),
    s("aoqi", "", &["Aoqi"]),
    s("qifeng", "", &["Qifeng"]),
    s("sihua", "", &["Sihua"]),
    s("pijian", "", &["Pijian"]),
    s("wentao", "", &["Wentao"]),
    s("sizhe", "", &["Sizhe"]),
    s("peizhi", "", &["Peizhi", "Peizhe"]),
    s("minhe", "", &["Minhe"]),
    s("rhukha", "", &["Rhukha"]),
    s("armun", "", &["Armun"]),
    s("nutengov", "", &["Nutengov"]),
    s("vodan", "", &["Vodan"]),
    s("tathal", "", &["Tathal"]),
    s("ngaru", "", &["Ngaru"]),
    s("azha", "", &["Azha"]),
    s("balis", "", &["Balis"]),
    s("haenul", "", &["Haenul"]),
    s("luleva", "", &["Luleva"]),
    s("crone", "", &["Crone of Savheo"]),
    s("ovaka", "", &["Stone Rose of Ovaka", "Ovaka"]),
    s("horn", "", &["horn of Vadagar", "Horn of Vadagar", "Legend of the horn"]),
    s("elodach", "", &["Elodach"]),
    s("drego", "", &["Drego"]),
    s("jinyan", "", &["Jinyan"]),
    s("korel", "", &["Lord Korel", "Korel"]),
    s("ilion", "", &["Lord Ilion", "Ilion"]),
    s("horum", "", &["Sir Horum"]),
];

struct Name {
    text: &'static str,
    script: &'static str,
    /// Number of the subject and of the name in it; `NONE` for the phrases that count for nothing.
    subject: usize,
    rank: usize,
}
const NONE: usize = usize::MAX;

/// One place in a text where a subject is named.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub subject: usize,
    pub rank: usize,
    pub at: usize,
    pub end: usize,
}

pub struct Finder {
    /// By first letter (its small form), longest name first.
    names: Vec<Name>,
    from: [u16; 257],
    /// Of each first letter, small and large apart, the second letters there are, as bits of their last five: most words end here.
    second: [u32; 256],
}

fn low(b: u8) -> u8 {
    b.to_ascii_lowercase()
}
fn letter(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b >= 0x80
}
/// Scripts are written with large and small letters without a rule.
fn begins(script: &str, with: &str) -> bool {
    script.len() >= with.len() && script.as_bytes()[..with.len()].eq_ignore_ascii_case(with.as_bytes())
}

impl Finder {
    pub fn new() -> Finder {
        Finder::of(SUBJECTS.iter().map(|s| s.names), NOT_THESE)
    }
    pub fn of(subjects: impl Iterator<Item = &'static [&'static str]>, not: &[&'static str]) -> Finder {
        let mut names: Vec<Name> = Vec::new();
        for (subject, list) in subjects.enumerate() {
            for (rank, n) in list.iter().enumerate() {
                let (script, text) = n.split_once(':').unwrap_or(("", n));
                names.push(Name { text, script, subject, rank });
            }
        }
        // every name has two letters or more
        names.extend(not.iter().map(|&text| Name { text, script: "", subject: NONE, rank: 0 }));
        names.sort_by_key(|n| (low(n.text.as_bytes()[0]), usize::MAX - n.text.len()));
        let mut from = [names.len() as u16; 257];
        for (i, n) in names.iter().enumerate().rev() {
            from[low(n.text.as_bytes()[0]) as usize] = i as u16;
        }
        for i in (0..256).rev() {
            from[i] = from[i].min(from[i + 1]);
        }
        let mut second = [0; 256];
        for n in &names {
            let p = n.text.as_bytes();
            second[p[0] as usize] |= 1 << (p[1] & 31);
            second[p[0].to_ascii_uppercase() as usize] |= 1 << (p[1] & 31);
        }
        Finder { names, from, second }
    }

    /// Every name in `text`, from left to right.
    pub fn find(&self, script: &str, text: &str, out: &mut Vec<Hit>) {
        out.clear();
        let t = text.as_bytes();
        let mut i = 0;
        while i < t.len() {
            if !letter(t[i]) {
                i += 1;
                continue;
            }
            let c = low(t[i]) as usize;
            let mut end = i;
            let may = t.get(i + 1).is_some_and(|b| self.second[t[i] as usize] >> (b & 31) & 1 != 0);
            for n in if may { &self.names[self.from[c] as usize..self.from[c + 1] as usize] } else { &[] } {
                let p = n.text.as_bytes();
                // most names fall at their last letter: cheaper than comparing the whole
                if t.len() - i < p.len() || t[i + p.len() - 1] != p[p.len() - 1] || t[i + 1..i + p.len()] != p[1..] || t.get(i + p.len()).is_some_and(|&b| letter(b)) {
                    continue;
                }
                // a small first letter in the list stands for both
                if t[i] != p[0] && !(p[0].is_ascii_lowercase() && low(t[i]) == p[0]) || !begins(script, n.script) {
                    continue;
                }
                end = i + p.len();
                if n.subject != NONE {
                    out.push(Hit { subject: n.subject, rank: n.rank, at: i, end });
                }
                break;
            }
            if end > i {
                i = end;
            } else {
                while i < t.len() && letter(t[i]) {
                    i += 1;
                }
            }
        }
    }
}

impl Default for Finder {
    fn default() -> Finder {
        Finder::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    fn keys(script: &str, text: &str) -> Vec<&'static str> {
        let mut h = Vec::new();
        Finder::new().find(script, text, &mut h);
        h.iter().map(|h| SUBJECTS[h.subject].key).collect()
    }

    #[test]
    fn whole_words_with_a_capital() {
        assert_eq!(keys("", "Masad's miller, Masadian miller, masad."), vec!["masad"]);
        assert_eq!(keys("", "A keeper keeps the keep. Keep out! The Keep, then."), vec!["the-keep"]);
        assert_eq!(keys("", "In chaos there is a flood of creation."), Vec::<&str>::new());
        assert_eq!(keys("", "The prophecy, the prophecys."), vec!["prophecy"]);
        assert_eq!(keys("", "Ágalienne Galienneé Galienne"), vec!["galienne"]);
    }
    #[test]
    fn the_longest_name_counts() {
        assert_eq!(keys("", "Order of Iona on Iona"), vec!["order-iona", "iona"]);
        assert_eq!(keys("", "Tower of Eleh, Eleh"), vec!["eleh", "eleh"]);
        assert_eq!(keys("", "Second Chaos, the Chaos"), vec!["second-chaos", "chaos"]);
    }
    #[test]
    fn oaths_do_not_count() {
        assert_eq!(keys("", "Sweet Laharah! By the sword of Urath!"), Vec::<&str>::new());
        assert_eq!(keys("", "The sword of Urath"), vec!["urath"]);
    }
    #[test]
    fn some_names_only_at_their_place() {
        assert_eq!(keys("IonaEXT_v2", "the Order"), vec!["order-iona"]);
        assert_eq!(keys("templeint", "our Order"), vec!["temple-urath"]);
        assert_eq!(keys("masad", "the Order"), Vec::<&str>::new());
    }
    #[test]
    fn the_list_is_sound() {
        let mut keys: Vec<_> = SUBJECTS.iter().map(|s| s.key).collect();
        keys.sort_unstable();
        assert!(keys.windows(2).all(|w| w[0] != w[1]));
        let mut names: Vec<_> = SUBJECTS.iter().flat_map(|s| s.names).collect();
        assert!(names.iter().all(|n| !n.is_empty()));
        names.sort_unstable();
        assert!(names.windows(2).all(|w| w[0] != w[1]), "one name, one subject");
        // the first name of a subject is a title: it must not depend on the place
        assert!(SUBJECTS.iter().all(|s| !s.names.is_empty() && !s.names[0].contains(':')));
    }
}
