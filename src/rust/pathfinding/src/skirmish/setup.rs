//! A battle's setup as data: what a setup file says, its limits, the setups that come with the game, and what a hero of a level wears and has
//! learnt. Nothing here touches the game, so all of it is tested by `cargo test`.
//!
//! A setup file is plain text, one `key = value` per line, `#` starts a remark. `friend` and `enemy` lines may come five times each:
//!     enemy = 10 x Orenian Soldier1, level 6
use crate::friendly_fire::FriendlyFire;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use alloc::{format, vec};

/// At most this many fighters on a side (the hero's party is not counted), and on both sides together with the party.
pub const MAX_SIDE: usize = 40;
pub const MAX_ALL: usize = 100;
/// Character slots of the game's pool that stay free: a summoned creature needs one, and so do the creatures some of them call.
pub const FREE_SLOTS: usize = 15;
pub const MAX_GROUPS: usize = 5;
/// The story's heroes end at 25; what the game does beyond 30 was not tried.
pub const MAX_LEVEL: i32 = 30;
/// Seconds between the sides' standing there and the fight.
pub const READY: f32 = 4.0;
pub const MAX_READY: f32 = 30.0;

/// The four heroes in the game's own order (the number is the species).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hero {
    Joseph,
    Jekhar,
    Flece,
    Rosalind,
}
pub const HEROES: [Hero; 4] = [Hero::Joseph, Hero::Jekhar, Hero::Flece, Hero::Rosalind];
impl Hero {
    pub fn name(self) -> &'static str {
        ["Joseph", "Jekhar", "Flece", "Rosalind"][self as usize]
    }
}

/// A level to fight in. `x`, `z`: the middle of its widest free ground, where the two sides meet; the hero's side stands back from there against
/// (`dx`, `dz`) and looks that way. Measured with `battle room` on 2026-12-25 (src/rust/notes/r19-skirmish.md).
pub struct Place {
    pub level: &'static str,
    pub shown: &'static str,
    pub x: f32,
    pub z: f32,
    pub dx: f32,
    pub dz: f32,
}
pub const PLACES: [Place; 3] = [
    Place { level: "Rand-Grassland01", shown: "Grassland", x: 49.0, z: -60.0, dx: 0.0, dz: -1.0 },
    Place { level: "rand-hills01", shown: "Hills", x: -13.0, z: 13.0, dx: 0.0, dz: 1.0 },
    Place { level: "Rand-Desert", shown: "Desert", x: 18.0, z: 10.0, dx: 0.0, dz: -1.0 },
];

/// The kinds of creature a group can be: those the trial of round 19 saw fighting (src/rust/notes/r19-battle.md), without bosses, the heroes
/// themselves and those that stand still.
pub const KINDS: [&str; 88] = [
    "Medevan Soldier1", "Medevan Elite Guard", "Medevan Archer", "Medevan Knight1", "Medevan Knight2", "Medevan Knight3", "Sornehan", "Sornehan Knight",
    "Palace Guard", "Temple Guard", "Black Knight", "Generic Fighter", "Generic Mage", "Barbarian Fighter", "Slave Driver", "Orenian Scout",
    "Orenian Soldier1", "Orenian Soldier2", "Orenian Archer", "Orenian Samurai", "Elite Samurai", "Celestial Samurai", "KungFu Monk", "KungFu Monkette",
    "Jade Temple Soldier", "Jade Temple Priest", "Khosani Warrior1", "Khosani Warrior2", "Khosani Warrior3", "Khosani General", "Bone Servant",
    "Bone Servant2", "Bone Knight1", "Bone Knight2", "Bone Mage", "Bone King", "Burning Bone Knight", "Frozen Bone Knight", "Mummy", "Wraith", "Lich",
    "Archlich", "Golem", "Grey Stone Golem", "Iron Golem", "Steel Golem", "Brass Golem", "Broken Brass Golem", "Onyx Golem", "Jade Golem", "Red Minotaur",
    "Blue Minotaur", "Sand Minotaur", "Normal Rokhul", "Red Rokhul", "Sand Rokhul", "Crystal Rokhul", "Gargoyle", "Onyx Gargoyle", "Gorgonne",
    "Greater Gorgonne", "Oni Male", "Blue Oni Male", "Red Oni Female", "Oni Mage", "OG Mage", "Onif", "Black Imp", "Blue Imp", "Fire Imp", "Green Imp",
    "Baby Bacite", "Blue Bacite", "Brown Bacite", "Green Bacite", "Red Bacite", "Bacite Shaman", "Alligator Beast", "Fire Salamanka",
    "Blackfire Elemental", "Blood Elemental", "Mist Elemental", "Poison Elemental", "Blade of Urath", "Ice Witch", "Forest Hag", "Spirit Of Laharah",
    "Cabbit",
];

#[derive(Clone, PartialEq, Debug)]
pub struct Group {
    /// The game's own name of the kind (one of `KINDS`).
    pub kind: String,
    pub count: usize,
    pub level: i32,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Setup {
    /// What the player reads.
    pub name: String,
    pub level: String,
    pub hero: Hero,
    pub hero_level: i32,
    pub companions: Vec<Hero>,
    /// Whom spells hurt on the caster's own side; the story's own setting does not count in a battle.
    pub friendly_fire: FriendlyFire,
    pub ready: f32,
    pub friends: Vec<Group>,
    pub enemies: Vec<Group>,
}

impl Default for Setup {
    fn default() -> Setup {
        Setup {
            name: "My battle".into(),
            level: PLACES[0].level.into(),
            hero: Hero::Joseph,
            hero_level: 10,
            companions: Vec::new(),
            friendly_fire: FriendlyFire::Off,
            ready: READY,
            friends: Vec::new(),
            enemies: Vec::new(),
        }
    }
}

fn same(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}
pub fn hero_by_name(s: &str) -> Option<Hero> {
    HEROES.into_iter().find(|h| same(h.name(), s))
}
/// The game's own spelling of a kind.
pub fn kind_by_name(s: &str) -> Option<&'static str> {
    KINDS.into_iter().find(|k| same(k, s))
}
pub fn number(groups: &[Group]) -> usize {
    // a file can say anything: no overflow on the way to "too many"
    groups.iter().fold(0usize, |n, g| n.saturating_add(g.count))
}

impl Setup {
    pub fn place(&self) -> Option<&'static Place> {
        PLACES.iter().find(|p| same(p.level, &self.level))
    }

    /// Everything a battle needs to be sound, or one sentence for the player.
    pub fn check(&self) -> Result<(), String> {
        let levels = |l: i32| (1..=MAX_LEVEL).contains(&l);
        if self.name.trim().is_empty() || self.name.chars().count() > 40 || self.name.contains(|c: char| c.is_control() || c == '#') {
            return Err("The battle needs a name of 1 to 40 letters, without a #.".into());
        }
        if self.place().is_none() {
            return Err(format!("There is no battlefield \"{}\".", self.level));
        }
        if !levels(self.hero_level) {
            return Err(format!("The hero's level must be 1 to {MAX_LEVEL}."));
        }
        if self.companions.len() > 3 {
            return Err("At most three companions.".into());
        }
        for (i, c) in self.companions.iter().enumerate() {
            if *c == self.hero || self.companions[..i].contains(c) {
                return Err(format!("{} is in the party twice.", c.name()));
            }
        }
        if !(0.0..=MAX_READY).contains(&self.ready) {
            return Err(format!("The pause before the fight must be 0 to {MAX_READY} seconds."));
        }
        for (side, groups) in [("Your side", &self.friends), ("The enemy", &self.enemies)] {
            if groups.len() > MAX_GROUPS {
                return Err(format!("{side} has {} groups; at most {MAX_GROUPS}.", groups.len()));
            }
            for g in groups {
                if kind_by_name(&g.kind).is_none() {
                    return Err(format!("There is no fighter \"{}\".", g.kind));
                }
                if g.count == 0 {
                    return Err(format!("A group of {} is empty.", g.kind));
                }
                if !levels(g.level) {
                    return Err(format!("The level of {} must be 1 to {MAX_LEVEL}.", g.kind));
                }
            }
            if number(groups) > MAX_SIDE {
                return Err(format!("{side} has {} fighters; at most {MAX_SIDE}.", number(groups)));
            }
        }
        if self.enemies.is_empty() {
            return Err("There is no enemy.".into());
        }
        let all = self.total();
        if all > MAX_ALL {
            return Err(format!("{all} fighters in all; at most {MAX_ALL}."));
        }
        Ok(())
    }

    /// Everybody on the field: the party and both sides' groups.
    pub fn total(&self) -> usize {
        1 + self.companions.len() + number(&self.friends).saturating_add(number(&self.enemies))
    }

    /// The battle in a sentence for the list.
    pub fn describe(&self) -> String {
        let men = |n: usize, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
        let mut with: Vec<String> = self.companions.iter().map(|c| c.name().into()).collect();
        if !self.friends.is_empty() {
            with.push(men(number(&self.friends), "friend", "friends"));
        }
        let with = match with.split_last() {
            None => "alone".into(),
            Some((last, [])) => format!("with {last}"),
            Some((last, more)) => format!("with {} and {last}", more.join(", ")),
        };
        let place = self.place().map_or("?", |p| p.shown);
        format!("{place}: {}, level {}, {with} against {}.", self.hero.name(), self.hero_level, men(number(&self.enemies), "enemy", "enemies"))
    }

    /// The setup as its file's text.
    pub fn write(&self) -> String {
        let mut s = format!("# A battle of Summoner\r\nname = {}\r\nlevel = {}\r\nhero = {}\r\nhero_level = {}\r\n", self.name, self.level, self.hero.name(),
                            self.hero_level);
        let names: Vec<&str> = self.companions.iter().map(|h| h.name()).collect();
        s += &format!("companions = {}\r\nfriendly_fire = {}\r\nready = {}\r\n", names.join(", "), self.friendly_fire.name(), self.ready);
        for (key, groups) in [("friend", &self.friends), ("enemy", &self.enemies)] {
            for g in groups {
                s += &format!("{key} = {} x {}, level {}\r\n", g.count, g.kind, g.level);
            }
        }
        s
    }

    /// A file's text as a checked setup. The message names the line that is wrong.
    pub fn parse(text: &str) -> Result<Setup, String> {
        let mut s = Setup::default();
        let mut enemy_seen = false;
        for (i, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
            let line = line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let wrong = |what: &str| format!("Line {}: {what}", i + 1);
            let (key, value) = line.split_once('=').map(|(k, v)| (k.trim(), v.trim())).ok_or_else(|| wrong("no \"=\"."))?;
            let hero = |v: &str| hero_by_name(v).ok_or_else(|| wrong(&format!("there is no hero \"{v}\".")));
            let int = |v: &str| v.parse::<i32>().map_err(|_| wrong(&format!("\"{v}\" is no number.")));
            match key.to_ascii_lowercase().as_str() {
                "name" => s.name = value.into(),
                "level" => s.level = value.into(),
                "hero" => s.hero = hero(value)?,
                "hero_level" => s.hero_level = int(value)?,
                "companions" => s.companions = value.split(',').map(str::trim).filter(|v| !v.is_empty()).map(hero).collect::<Result<_, _>>()?,
                "friendly_fire" => s.friendly_fire = FriendlyFire::parse(value).ok_or_else(|| wrong("friendly_fire is Original, Off or On."))?,
                "ready" => s.ready = value.parse::<f32>().map_err(|_| wrong(&format!("\"{value}\" is no number.")))?,
                "friend" => s.friends.push(group(value).ok_or_else(|| wrong("a group is written \"10 x Bone Mage, level 5\"."))?),
                "enemy" => {
                    enemy_seen = true;
                    s.enemies.push(group(value).ok_or_else(|| wrong("a group is written \"10 x Bone Mage, level 5\"."))?)
                }
                _ => return Err(wrong(&format!("\"{key}\" is no setting of a battle."))),
            }
        }
        if !enemy_seen {
            return Err("There is no enemy.".into());
        }
        s.check()?;
        Ok(s)
    }
}

/// "10 x Orenian Soldier1, level 6"
fn group(v: &str) -> Option<Group> {
    let (count, rest) = v.split_once(|c| c == 'x' || c == 'X')?;
    let (kind, level) = rest.rsplit_once(',')?;
    let level = level.trim().to_ascii_lowercase();
    let kind = kind.trim();
    Some(Group {
        kind: kind_by_name(kind).unwrap_or(kind).to_string(),
        count: count.trim().parse().ok()?,
        level: level.strip_prefix("level")?.trim().parse().ok()?,
    })
}

/// A setup's file name without folder and ending: letters, digits, space, `-` and `_`, so that no name leads out of the folder or is one that
/// Windows keeps for itself.
pub fn name_ok(name: &str) -> bool {
    let bytes = name.as_bytes();
    let plain = |b: &u8| b.is_ascii_alphanumeric() || matches!(b, b' ' | b'-' | b'_');
    let device = ["con", "prn", "aux", "nul"].iter().any(|d| same(d, name))
        || (bytes.len() == 4 && ["com", "lpt"].iter().any(|d| same(d, &name[..3])) && bytes[3].is_ascii_digit());
    !bytes.is_empty() && bytes.len() <= 32 && bytes.iter().all(plain) && bytes[0] != b' ' && bytes[bytes.len() - 1] != b' ' && !device
}

// ---- The setups that come with the game ------------------------------------------------------------------------------------------------------

/// (file name, setup), in the order the player sees them.
pub fn built_in() -> Vec<(&'static str, Setup)> {
    let g = |count, kind: &str, level| Group { kind: kind.into(), count, level };
    use Hero::*;
    vec![
        ("first-fight", Setup {
            name: "First fight".into(),
            hero_level: 13,
            companions: vec![Jekhar, Rosalind],
            friends: vec![g(2, "Medevan Knight1", 6)],
            enemies: vec![g(36, "Orenian Scout", 7)],
            ..Setup::default()
        }),
        ("border-raid", Setup {
            name: "Border raid".into(),
            hero_level: 12,
            companions: vec![Flece, Jekhar],
            friends: vec![g(4, "Medevan Knight1", 6), g(2, "Medevan Archer", 5)],
            enemies: vec![g(27, "Orenian Soldier1", 6), g(5, "Orenian Archer", 5)],
            ..Setup::default()
        }),
        ("night-of-bones", Setup {
            name: "Night of bones".into(),
            level: PLACES[1].level.into(),
            hero_level: 18,
            companions: vec![Rosalind, Jekhar],
            friends: vec![g(9, "Medevan Knight3", 9)],
            enemies: vec![g(15, "Bone Knight1", 6), g(22, "Bone Servant", 6), g(2, "Bone Mage", 6), g(1, "Bone King", 7)],
            ..Setup::default()
        }),
        ("the-great-field", Setup {
            name: "The great field".into(),
            hero_level: 22,
            companions: vec![Jekhar, Flece, Rosalind],
            friends: vec![g(14, "Medevan Knight3", 10), g(7, "Medevan Archer", 10)],
            enemies: vec![g(28, "Orenian Soldier2", 9), g(8, "Orenian Archer", 9), g(2, "Bone Mage", 7), g(2, "Red Minotaur", 10)],
            ..Setup::default()
        }),
        ("lost-in-the-desert", Setup {
            name: "Lost in the desert".into(),
            level: PLACES[2].level.into(),
            hero_level: 26,
            companions: vec![Rosalind, Flece],
            enemies: vec![g(20, "Orenian Soldier2", 9), g(3, "Orenian Archer", 6)],
            ..Setup::default()
        }),
        ("host-against-host", Setup {
            name: "Host against host".into(),
            hero_level: 24,
            companions: vec![Jekhar, Flece, Rosalind],
            friends: vec![g(26, "Medevan Knight3", 12), g(14, "Medevan Archer", 11)],
            enemies: vec![g(24, "Orenian Soldier2", 14), g(10, "Orenian Archer", 14), g(6, "Red Minotaur", 13)],
            ..Setup::default()
        }),
    ]
}

// ---- A hero of a level -----------------------------------------------------------------------------------------------------------------------

/// What a hero wears from level `from` on (the sets are what the story's parties wore at that point, testsaves/playthrough), and the skill in
/// heavy arms its heaviest piece asks for.
pub struct Outfit {
    pub from: i32,
    pub heavy: u8,
    pub items: &'static [&'static str],
}
const fn outfit(from: i32, heavy: u8, items: &'static [&'static str]) -> Outfit {
    Outfit { from, heavy, items }
}
/// By hero; the last one whose level is reached counts.
const OUTFITS: [[Outfit; 4]; 4] = [
    [
        outfit(1, 0, &["Silk Gloves", "Leather Boots", "Short Sword", "Leather Jerkin", "Blue Pants"]),
        outfit(9, 70, &["Necklace of Defense", "Leather Gauntlets", "Studded Boots", "Sword of Spirits", "Round Shield", "Chainmail Tunic", "Studded Pants"]),
        outfit(12, 60, &["Medallion of Power", "Steel Gauntlets", "Battle Boots", "Logaros Longsword", "Kite Shield", "Haramaki", "Chainmail Leggings"]),
        outfit(21, 90, &["Summoner's Torque", "Summoner Gauntlets", "Summoner Sabaton", "Sword of Summoners", "Summoner Chainmail", "Summoner Leggings"]),
    ],
    [
        outfit(1, 0, &["Leather Gloves", "High Leather Boots", "Medevan War Axe", "Leather Armor"]),
        outfit(9, 40, &["Barbarian's Torque", "Berserker Ring", "Iron Gauntlets", "Heavy Boots", "Heavy War Axe", "Boiled Leather"]),
        outfit(12, 90, &["Berserker's Torque", "Onslaught Ring", "Plate Gauntlets", "Sabatons", "Foecleaver", "Breastplate"]),
        outfit(21, 80, &["Battle Torque", "Onslaught Ring", "Ring of Puissance", "Hero's Gauntlets", "Hero's Sabaton", "Ghork Smashor", "Hero's Platemail"]),
    ],
    [
        outfit(1, 0, &["Leather Gloves", "High Leather Boots", "Sharp Dagger", "Leather Jerkin", "Studded Pants"]),
        outfit(9, 20, &["Thief's Torque", "Ring of Thieves", "Thief's Gauntlets", "High Leather Boots", "Fiery Falchion", "Leather Jerkin", "Studded Pants"]),
        outfit(12, 30, &["Necklace of Stealth", "Ring of Shadows", "Shadow Gauntlets", "Boots of Stealth", "Gutting Dirk", "Shadow Haramaki", "Prowler Leggings"]),
        outfit(21, 80, &["Necklace of Anshu", "Ring of Shadows", "Gloves of Pilfering", "Boots of Stealth", "Decapitator", "Shadow Platemail"]),
    ],
    [
        outfit(1, 0, &["Cloth Gloves", "High Leather Boots", "Quarterstaff", "Quilted Robe"]),
        outfit(9, 0, &["Blessed Necklace", "Ring of Blessings", "Cloth Gloves", "High Leather Boots", "Hardwood Staff", "Quilted Holy Robe", "Silk Breeches"]),
        outfit(12, 0, &["Collar of Health", "Ring of Recovery", "Magus Gauntlets", "Magus Boots", "Nagitana", "Arcticus Mantellum", "Magus Leggings"]),
        outfit(21, 0, &["Medallion of Vigor", "Ring of the Gods", "The Dragon's want", "Magus Boots", "Thunder Nagitana", "Draco Robe", "Magus Leggings"]),
    ],
];
pub fn outfit_of(hero: Hero, level: i32) -> &'static Outfit {
    let sets = &OUTFITS[hero as usize];
    sets.iter().rev().find(|o| level >= o.from).unwrap_or(&sets[0])
}

/// The summoning rings with the level the story's Joseph has them from: (ring, the savegame's counter of its experience).
pub const RINGS: [(&str, &str, i32); 8] = [
    ("Ring of Darkness", "dark_ring_xp", 5),
    ("Ring of Light", "light_ring_xp", 10),
    ("Ring of Fire", "fire_ring_xp", 11),
    ("Ring of Stone", "stone_ring_xp", 11),
    ("Ring of Water", "water_ring_xp", 15),
    ("Ring of Four Winds", "wind_ring_xp", 19),
    ("Ring of Forest", "forest_ring_xp", 20),
    ("Ring of Jade", "jade_ring_xp", 21),
];

/// The skills (engine/characterinfo/characterinfo.h) a hero's points go into first, with how far; what is left is spread over the others.
const HEAVY_ARMS: u8 = 8;
const FOCUS: [&[(u8, u8)]; 4] = [
    // sword, summon, fire, holy, heal, parry, dodge
    &[(3, 70), (27, 50), (32, 40), (31, 50), (28, 40), (9, 40), (11, 40)],
    // axe, blunt, parry, counter-attack, critical hit, double attack
    &[(4, 80), (5, 60), (9, 50), (10, 50), (12, 50), (13, 40)],
    // sword, critical and back stab, dodge, dark
    &[(3, 80), (18, 60), (11, 60), (17, 40), (29, 40), (13, 40)],
    // heal, energy, fire, ice, staff
    &[(28, 80), (30, 50), (32, 40), (33, 50), (6, 40), (31, 50)],
];

/// The skill points the story gives a hero up to a level (experience.tbl, column SPG).
pub fn skill_points(level: i32) -> i32 {
    (2..=level).map(|l| if (7..20).contains(&l) { 3 } else { 2 }).sum()
}

/// A hero's skills: `known` are the skills it can have, with the level each starts at (the game's own table, 10 to begin with). Every point is
/// worth 10, no skill goes above ten times the level or 100, as in the game's own skill screen.
pub fn train(hero: Hero, level: i32, known: &[(u8, i32)]) -> Vec<(u8, u8)> {
    let mut skills: Vec<(u8, u8)> = known.iter().filter(|k| k.1 <= level).map(|k| (k.0, 10)).collect();
    let cap = (level.clamp(1, 10) * 10) as u8;
    let mut points = skill_points(level);
    let mut raise = |id: u8, to: u8, by: i32| {
        if let Some(s) = skills.iter_mut().find(|s| s.0 == id) {
            for _ in 0..by {
                if points > 0 && s.1 < to.min(cap) {
                    s.1 += 10;
                    points -= 1;
                }
            }
        }
        points
    };
    raise(HEAVY_ARMS, outfit_of(hero, level).heavy, 10);
    // all of them a step at a time: a low level gets some of each
    for _ in 0..10 {
        for &(id, to) in FOCUS[hero as usize] {
            raise(id, to, 1);
        }
    }
    for _ in 0..10 {
        for k in known {
            raise(k.0, 100, 1);
        }
    }
    skills
}

// ---- The field --------------------------------------------------------------------------------------------------------------------------------

/// How far each side's first row stands from the middle, and the fighters from each other.
pub const FRONT: f32 = 8.0;
pub const SPACING: f32 = 1.5;
/// The party stands this far in front of its side's first row.
pub const PARTY_AHEAD: f32 = 2.5;

/// The cells of a side's block in the order they are filled: rows of ten from the front, each row from its middle outwards. (to the side, to the back)
/// Cells that are no free ground are left out by the caller, which is why there are more than a side needs.
pub fn cells(spacing: f32) -> impl Iterator<Item = (f32, f32)> {
    (0..12i32).flat_map(move |row| (0..10i32).map(move |i| {
        let side = (i / 2) as f32 + 0.5;
        (if i % 2 == 0 { side } else { -side } * spacing, row as f32 * spacing)
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn g(count: usize, kind: &str, level: i32) -> Group {
        Group { kind: kind.into(), count, level }
    }
    fn small() -> Setup {
        Setup { enemies: vec![g(3, "Bone Mage", 5)], ..Setup::default() }
    }

    #[test]
    fn a_file_comes_back_the_same() {
        for (file, s) in built_in() {
            assert!(name_ok(file), "{file}");
            assert_eq!(s.check(), Ok(()), "{file}");
            assert_eq!(Setup::parse(&s.write()), Ok(s), "{file}");
        }
        let s = Setup { companions: vec![Hero::Flece, Hero::Jekhar], friendly_fire: FriendlyFire::On, ready: 2.5, friends: vec![g(2, "Golem", 30)], ..small() };
        assert_eq!(Setup::parse(&s.write()), Ok(s));
    }

    #[test]
    fn a_file_written_by_hand() {
        let s = Setup::parse("\u{feff}# mine\n\n  NAME= A fight  # not this\nhero =rosalind\ncompanions=\nenemy= 3 X bone mage ,  Level 5\n").unwrap();
        assert_eq!((s.name.as_str(), s.hero, s.companions.len()), ("A fight", Hero::Rosalind, 0));
        assert_eq!(s.enemies, vec![g(3, "Bone Mage", 5)]);
        assert_eq!((s.level.as_str(), s.ready, s.friendly_fire), (PLACES[0].level, READY, FriendlyFire::Off));
    }

    #[test]
    fn a_wrong_file_says_where() {
        let bad = |t: &str| Setup::parse(t).unwrap_err();
        assert_eq!(bad("name = x\nfoe = 1"), "Line 2: \"foe\" is no setting of a battle.");
        assert_eq!(bad("enemy"), "Line 1: no \"=\".");
        assert_eq!(bad("hero = Yago"), "Line 1: there is no hero \"Yago\".");
        assert_eq!(bad("hero_level = many"), "Line 1: \"many\" is no number.");
        for t in ["Bone Mage", "3 Bone Mage, level 5", "3 x Bone Mage", "3 x Bone Mage, 5", "-3 x Bone Mage, level 5", "3 x Bone Mage, level", ""] {
            assert!(bad(&format!("enemy = {t}")).starts_with("Line 1: a group is written"), "{t}");
        }
        assert_eq!(bad("name = x"), "There is no enemy.");
        assert_eq!(bad("enemy = 3 x Dragon King, level 5"), "There is no fighter \"Dragon King\".");
        assert_eq!(bad("ready = nan\nenemy = 3 x Bone Mage, level 5"), "The pause before the fight must be 0 to 30 seconds.");
    }

    #[test]
    fn limits() {
        let err = |s: Setup| s.check().unwrap_err();
        assert_eq!(small().check(), Ok(()));
        assert_eq!(Setup { enemies: vec![g(40, "Bone Mage", 5)], friends: vec![g(40, "Golem", 1)], ..small() }.check(), Ok(()));
        assert_eq!(err(Setup { enemies: vec![g(20, "Bone Mage", 5), g(21, "Golem", 5)], ..small() }), "The enemy has 41 fighters; at most 40.");
        assert_eq!(err(Setup { friends: vec![g(41, "Bone Mage", 5)], ..small() }), "Your side has 41 fighters; at most 40.");
        assert_eq!(err(Setup { enemies: vec![g(1, "Golem", 5); 6], ..small() }), "The enemy has 6 groups; at most 5.");
        assert_eq!(err(Setup { enemies: vec![g(usize::MAX, "Golem", 5); 2], ..small() }), format!("The enemy has {} fighters; at most 40.", usize::MAX));
        assert_eq!(err(Setup { enemies: vec![g(0, "Golem", 5)], ..small() }), "A group of Golem is empty.");
        assert_eq!(err(Setup { enemies: vec![g(1, "Golem", 31)], ..small() }), "The level of Golem must be 1 to 30.");
        assert_eq!(err(Setup { hero_level: 0, ..small() }), "The hero's level must be 1 to 30.");
        assert_eq!(err(Setup { companions: vec![Hero::Joseph], ..small() }), "Joseph is in the party twice.");
        assert_eq!(err(Setup { companions: vec![Hero::Flece, Hero::Flece], ..small() }), "Flece is in the party twice.");
        assert_eq!(err(Setup { level: "masad".into(), ..small() }), "There is no battlefield \"masad\".");
        assert!(err(Setup { name: " ".into(), ..small() }).starts_with("The battle needs a name"));
        // two full sides and a full party stay under the limit for all, and leave the summons their slots in the game's 175
        assert!(2 * MAX_SIDE + 4 <= MAX_ALL && MAX_ALL + FREE_SLOTS <= 175);
    }

    #[test]
    fn file_names() {
        for ok in ["a", "Border raid 2", "x_y-z", "company", "com10"] {
            assert!(name_ok(ok), "{ok}");
        }
        for bad in ["", "..", "a.b", "a/b", "a\\b", "c:x", " a", "a ", "con", "NUL", "Com1", "lpt9", "\u{fc}ber", "a\nb", "123456789012345678901234567890123"] {
            assert!(!name_ok(bad), "{bad}");
        }
    }

    #[test]
    fn kinds_and_places_are_there_once() {
        for (i, k) in KINDS.iter().enumerate() {
            assert!(!KINDS[..i].contains(k) && !k.contains(',') && !k.contains('#'), "{k}");
        }
        for p in &PLACES {
            assert_eq!(p.dx * p.dx + p.dz * p.dz, 1.0);
        }
    }

    #[test]
    fn a_trained_hero_can_wear_the_outfit() {
        // The game's own tables (data/party/game_player.rs), heavy arms and what comes before.
        let known: [&[(u8, i32)]; 4] = [
            &[(3, 1), (27, 1), (14, 1), (11, 1), (28, 1), (6, 5), (9, 6), (31, 7), (8, 8), (32, 9), (7, 10), (5, 12), (35, 13), (13, 14), (4, 15), (29, 16), (10, 17)],
            &[(4, 1), (3, 1), (11, 1), (8, 1), (9, 1), (14, 1), (5, 5), (10, 6), (15, 8), (12, 10), (13, 12), (35, 14), (28, 18)],
            &[(7, 1), (21, 1), (11, 1), (22, 1), (3, 1), (17, 1), (15, 4), (18, 5), (8, 6), (20, 7), (23, 8), (9, 10), (16, 11), (29, 14), (35, 16), (10, 18)],
            &[(6, 1), (28, 1), (30, 1), (11, 1), (19, 1), (35, 5), (29, 6), (32, 7), (31, 8), (7, 9), (33, 10), (16, 12), (9, 14), (12, 16)],
        ];
        for h in HEROES {
            for level in 1..=MAX_LEVEL {
                let skills = train(h, level, known[h as usize]);
                let spent: i32 = skills.iter().map(|s| s.1 as i32 / 10 - 1).sum();
                let room: i32 = skills.len() as i32 * (level.min(10) - 1);
                assert_eq!(spent, skill_points(level).min(room), "{} {level}", h.name());
                assert!(skills.iter().all(|s| s.1 <= 100 && s.1 as i32 <= 10 * level), "{} {level}", h.name());
                let need = outfit_of(h, level).heavy;
                let has = skills.iter().find(|s| s.0 == HEAVY_ARMS).map_or(0, |s| s.1);
                assert!(has >= need || (level == 1 && need <= 20), "{} {level}: heavy arms {has}, needs {need}", h.name());
            }
        }
    }

    #[test]
    fn cells_do_not_overlap() {
        let all: Vec<_> = cells(1.5).collect();
        assert_eq!((all.len(), all[0], all[1], all[10]), (120, (0.75, 0.0), (-0.75, 0.0), (0.75, 1.5)));
        for (i, a) in all.iter().enumerate() {
            assert!(all[..i].iter().all(|b| (a.0 - b.0).abs() + (a.1 - b.1).abs() > 1.4));
        }
    }
}
