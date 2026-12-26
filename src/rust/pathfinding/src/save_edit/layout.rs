//! A save in memory and where things are in it (docs/sum-exe/savegame.md). Every read and write is checked against the size.
use super::tables::{Tables, LEVEL_COUNT};
use super::text::{cat, hex8, name_hash, num, Text};
use alloc::vec::Vec;

/// Every save of v1.40 has this size (the engine takes others when their size table adds up).
pub const SAVE_SIZE: usize = 270_755;
pub const SECTION_COUNT: usize = 13;
/// In the order of the header's size table.
pub const SECTION_NAMES: [&str; SECTION_COUNT] = [
    "thumb", "level data", "conversation", "items", "inv", "le", "camera", "item_object", "quest_flag", "level_item", "two_stage",
    "automap_labels", "hot_buttons",
];
pub const SKILL_COUNT: usize = 36;
/// The party inventory's room, in entries.
pub const INVT_MAX_ENTRIES: usize = 0x209;
/// More type-7 records than this are not shown (a sound save has at most 5: four heroes and a summon).
pub const MAX_MEMBERS: usize = 16;
/// The picture on the Load screen: RGB565, row by row.
pub const THUMB_WIDTH: usize = 201;
pub const THUMB_HEIGHT: usize = 151;

const HEADER_SIZE: usize = 0x200;
const SIZE_TABLE: usize = 0x1b0;
pub(super) const DESCRIPTION: usize = 0xb0;
pub(super) const DESCRIPTION_ROOM: usize = 0x100;
const LEVEL_DATA: usize = 1;
const ITEMS: usize = 3;
const INVENTORY: usize = 4;
const LIVING: usize = 5;
const QUESTS: usize = 8;
/// The inventory comes before the conversations in the file, but after them in the size table.
const FILE_ORDER: [usize; SECTION_COUNT] = [0, 1, 4, 2, 3, 5, 6, 7, 8, 9, 10, 11, 12];

const PARTY_NAMES: [&str; 4] = ["Joseph", "Flece", "Jekhar", "Rosalind"];
/// The type of a living party member's record.
const TYPE_MEMBER: i32 = 7;
/// What a record is made of: the name hash, then this many bytes; a type-7 record has 8 more.
const RECORD_BODY: usize = 0x17c;

/// A number of the party member's record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stat {
    Level,
    Xp,
    Hp,
    MaxHp,
    Ap,
    MaxAp,
    SkillPoints,
}

impl Stat {
    pub const ALL: [Stat; 7] = [Stat::Level, Stat::Xp, Stat::Hp, Stat::MaxHp, Stat::Ap, Stat::MaxAp, Stat::SkillPoints];
    pub fn label(self) -> &'static str {
        match self {
            Stat::Level => "Level",
            Stat::Xp => "XP",
            Stat::Hp => "HP",
            Stat::MaxHp => "Max HP",
            Stat::Ap => "AP",
            Stat::MaxAp => "Max AP",
            Stat::SkillPoints => "Skill points",
        }
    }
    /// From the record's name hash.
    fn offset(self) -> usize {
        4 + match self {
            Stat::Level => 0x144,
            Stat::Xp => 0x146,
            Stat::Hp => 0x14a,
            Stat::MaxHp => 0x14e,
            Stat::Ap => 0x152,
            Stat::MaxAp => 0x154,
            Stat::SkillPoints => 0x180,
        }
    }
}
const SKILLS_AT: usize = 4 + 0x120;

pub(super) fn array<const N: usize>(d: &[u8], at: usize) -> Option<[u8; N]> {
    d.get(at..at.checked_add(N)?)?.try_into().ok()
}
fn u32_at(d: &[u8], at: usize) -> Option<u32> {
    array(d, at).map(u32::from_le_bytes)
}
fn i32_at(d: &[u8], at: usize) -> Option<i32> {
    array(d, at).map(i32::from_le_bytes)
}
fn i16_at(d: &[u8], at: usize) -> Option<i16> {
    array(d, at).map(i16::from_le_bytes)
}
fn f32_at(d: &[u8], at: usize) -> Option<f32> {
    array(d, at).map(f32::from_le_bytes)
}
/// The text up to its first zero byte, at most `room` bytes.
fn string_at(d: &[u8], at: usize, room: usize) -> Text {
    let all = d.get(at..at.saturating_add(room)).unwrap_or(&[]);
    all.split(|c| *c == 0).next().unwrap_or(&[]).to_vec()
}

/// A save that passed the checks: at least a header long, version 39, no section of a negative size, the sizes add up to the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Save {
    data: Vec<u8>,
}

#[derive(Clone, Debug)]
pub struct Header {
    pub level: Text,
    pub script: Text,
    /// Seconds since the level was entered.
    pub level_time: f32,
    pub description: Text,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    pub hash: u32,
    pub count: i64,
    /// The charges left.
    pub charges: i32,
}

#[derive(Clone, Debug)]
pub struct Inventory {
    pub gold: i32,
    pub entries: Vec<Entry>,
    /// The chunk's closing length is right (else the game refuses the save).
    pub length_ok: bool,
}

#[derive(Clone, Debug)]
pub struct Member {
    /// The number of its record among all living things of the save.
    pub record: usize,
    pub(super) at: usize,
    pub hash: u32,
    /// None: not one of the four heroes (a summon).
    pub name: Option<&'static str>,
    pub level: i16,
    pub xp: i32,
    pub hp: f32,
    pub max_hp: f32,
    pub ap: i16,
    pub max_ap: i16,
    /// None: the record is cut off before them.
    pub skill_points: Option<i32>,
    pub dead: bool,
    pub skills: [u8; SKILL_COUNT],
    /// What is worn, as numbers in the save's list of item types (`item_types`); -1 = nothing.
    pub equipment: [i32; 9],
}

/// Where a level's story flags and variables are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Block {
    pub at: usize,
    pub size: usize,
    /// How often the level was entered.
    pub visits: i32,
}

impl Save {
    pub fn from_bytes(data: Vec<u8>) -> Result<Save, Text> {
        let s = Save { data };
        if s.data.len() < HEADER_SIZE || !s.data.starts_with(b"SAVg") {
            return Err(cat(&[b"not a Summoner save (no SAVg tag)"]));
        }
        let version = i32_at(&s.data, 4).unwrap_or(0);
        if version != 0x27 {
            return Err(cat(&[b"version ", &num(version as i64), b", Summoner v1.40 expects 39"]));
        }
        let mut end = HEADER_SIZE as i64;
        for i in 0..SECTION_COUNT {
            end = end.saturating_add(s.raw_size(i) as i64);
        }
        if end != s.data.len() as i64 {
            return Err(cat(&[
                b"the size table adds up to ", &num(end), b" bytes, the file has ", &num(s.data.len() as i64),
            ]));
        }
        // Not in the C engine: with one section reaching back over another, an edit of one could change the other.
        if let Some((_, name)) = SECTION_NAMES.iter().enumerate().find(|(i, _)| s.raw_size(*i) < 0) {
            return Err(cat(&[b"the size table is damaged (section ", name.as_bytes(), b" has a negative size)"]));
        }
        Ok(s)
    }

    pub fn bytes(&self) -> &[u8] {
        &self.data
    }
    pub fn into_bytes(self) -> Vec<u8> {
        self.data
    }

    fn raw_size(&self, section: usize) -> i32 {
        i32_at(&self.data, SIZE_TABLE.saturating_add(section.saturating_mul(4))).unwrap_or(0)
    }
    /// Start and end of a section; within the file for every checked save.
    fn section(&self, section: usize) -> (usize, usize) {
        let mut at = HEADER_SIZE;
        for i in FILE_ORDER {
            let end = at.saturating_add(usize::try_from(self.raw_size(i)).unwrap_or(0));
            if i == section {
                return (at, end);
            }
            at = end;
        }
        (at, at)
    }
    /// The section when it begins with its tag.
    fn chunk(&self, section: usize, tag: &[u8; 4]) -> Option<(usize, usize)> {
        let (at, end) = self.section(section);
        if array(&self.data, at)? == *tag { Some((at, end)) } else { None }
    }

    /// Writes nothing and says false when it does not fit.
    #[must_use]
    pub(super) fn put(&mut self, at: usize, bytes: &[u8]) -> bool {
        let Some(place) = at.checked_add(bytes.len()).and_then(|end| self.data.get_mut(at..end)) else { return false };
        for (to, from) in place.iter_mut().zip(bytes) {
            *to = *from;
        }
        true
    }

    pub fn header(&self) -> Header {
        Header {
            level: string_at(&self.data, 0x08, 0x80),
            script: string_at(&self.data, 0x88, 0x20),
            level_time: f32_at(&self.data, 0xac).unwrap_or(0.0),
            description: string_at(&self.data, DESCRIPTION, DESCRIPTION_ROOM),
        }
    }

    /// THUMB_WIDTH x THUMB_HEIGHT RGB565 pixels, None when the section has another size.
    pub fn thumbnail(&self) -> Option<&[u8]> {
        let (at, end) = self.section(0);
        self.data.get(at..end).filter(|p| p.len() == THUMB_WIDTH * THUMB_HEIGHT * 2)
    }

    pub fn inventory(&self) -> Result<Inventory, Text> {
        let (at, _) = self.chunk(INVENTORY, b"INVT").ok_or_else(|| cat(&[b"no INVT chunk"]))?;
        let cut = || cat(&[b"INVT chunk cut off"]);
        let gold = i32_at(&self.data, at.saturating_add(4)).ok_or_else(cut)?;
        let n = i32_at(&self.data, at.saturating_add(8)).ok_or_else(cut)?;
        // A negative count puts the closing length before the list; the C engine takes such a chunk when that is inside the file.
        let used = (n as i64).saturating_mul(12).saturating_add(12);
        let close = usize::try_from((at as i64).saturating_add(used)).ok().and_then(|at| i32_at(&self.data, at));
        let Some(close) = close else {
            return Err(cat(&[b"INVT entry count ", &num(n as i64), b" runs past the file"]));
        };
        let mut entries = Vec::new();
        let list = at.saturating_add(12)..at.saturating_add(usize::try_from(used).unwrap_or(0));
        for e in self.data.get(list).unwrap_or(&[]).chunks_exact(12) {
            if let (Some(hash), Some(count), Some(charges)) = (u32_at(e, 0), i32_at(e, 4), i32_at(e, 8)) {
                entries.push(Entry { hash, count: count as i64, charges });
            }
        }
        Ok(Inventory { gold, entries, length_ok: close as i64 == used.saturating_add(4) })
    }

    pub(super) fn put_gold(&mut self, gold: i32) -> bool {
        match self.chunk(INVENTORY, b"INVT") {
            Some((at, _)) => self.put(at.saturating_add(4), &gold.to_le_bytes()),
            None => false,
        }
    }

    /// The entries, their count and the closing length; the rest of the section becomes zero.
    pub(super) fn put_inventory(&mut self, entries: &[Entry]) -> Result<(), Text> {
        let (at, end) = self.section(INVENTORY);
        let room = end.saturating_sub(at.saturating_add(8));
        // Four bytes more than needed, as the C engine asks for (the section of v1.40 has room for far more than the list's limit).
        if entries.len() > INVT_MAX_ENTRIES || entries.len().saturating_mul(12).saturating_add(12) > room {
            return Err(cat(&[b"the party inventory is full"]));
        }
        let mut new = Vec::new();
        new.extend_from_slice(&(entries.len() as u32).to_le_bytes());
        for e in entries {
            let Ok(count) = i32::try_from(e.count) else {
                return Err(cat(&[b"an inventory count is out of range"]));
            };
            new.extend_from_slice(&e.hash.to_le_bytes());
            new.extend_from_slice(&count.to_le_bytes());
            new.extend_from_slice(&e.charges.to_le_bytes());
        }
        // The length counts the tag, the gold and itself.
        new.extend_from_slice(&(new.len().saturating_add(12) as u32).to_le_bytes());
        new.resize(room, 0);
        if self.put(at.saturating_add(8), &new) { Ok(()) } else { Err(cat(&[b"the INVT section runs past the file"])) }
    }

    /// The name hashes of the item types the save knows; a worn item is a number in this list.
    pub fn item_types(&self) -> Result<Vec<u32>, Text> {
        let (at, _) = self.chunk(ITEMS, b"ITEM").ok_or_else(|| cat(&[b"no ITEM chunk"]))?;
        let n = i32_at(&self.data, at.saturating_add(4)).ok_or_else(|| cat(&[b"ITEM chunk cut off"]))?;
        let from = at.saturating_add(8);
        let bytes = usize::try_from(n).unwrap_or(0).saturating_mul(4);
        let Some(list) = self.data.get(from..from.saturating_add(bytes)) else {
            return Err(cat(&[b"ITEM count ", &num(n as i64), b" runs past the file"]));
        };
        Ok(list.chunks_exact(4).filter_map(|h| u32_at(h, 0)).collect())
    }

    /// The living party members, in the order of their records. (A dead one has another type and no numbers in the save.)
    pub fn party(&self) -> Result<Vec<Member>, Text> {
        let (at, end) = self.chunk(LIVING, b"LENT").ok_or_else(|| cat(&[b"no LENT chunk"]))?;
        let count = i32_at(&self.data, at.saturating_add(0x30)).ok_or_else(|| cat(&[b"LENT chunk cut off"]))?;
        // The C engine walks on to the end of the file when the count is wrong; here a record must lie in its section.
        let d = self.data.get(..end).unwrap_or(&[]);
        let mut out = Vec::new();
        let mut at = at.saturating_add(0x34);
        for record in 0..usize::try_from(count).unwrap_or(0) {
            if at.saturating_add(4 + RECORD_BODY) > d.len() {
                break;
            }
            let mut size = 4 + RECORD_BODY;
            if i32_at(d, at.saturating_add(4)) == Some(TYPE_MEMBER) {
                size += 8;
                out.extend(member(d, at, record));
            }
            at = at.saturating_add(size);
        }
        Ok(out)
    }

    pub(super) fn put_skill(&mut self, m: &Member, id: usize, value: u8) -> bool {
        self.put(m.at.saturating_add(SKILLS_AT).saturating_add(id), &[value])
    }
    pub(super) fn put_stat(&mut self, m: &Member, stat: Stat, bytes: &[u8]) -> bool {
        self.put(m.at.saturating_add(stat.offset()), bytes)
    }

    /// Where each level's data is. Refused unless the tables give exactly the save's size, for else every place would be wrong.
    pub fn level_blocks(&self, t: &Tables) -> Result<Vec<Block>, Text> {
        if !t.have_events {
            return Err(cat(&[b"events.tbl not loaded"]));
        }
        let (base, end) = self.section(LEVEL_DATA);
        let mut at = base.saturating_add(LEVEL_COUNT * 4);
        let mut out = Vec::new();
        for i in 0..LEVEL_COUNT {
            let Some(l) = t.level(i) else { continue };
            // In 32 bits, as the game counts.
            let bits = l.layers.wrapping_mul(4096).wrapping_add(l.flags.len() as u32).wrapping_add(7);
            let size = ((bits / 8) as usize).saturating_add(l.ints.saturating_add(l.floats).saturating_mul(4));
            let visits = i32_at(&self.data, base.saturating_add(i.saturating_mul(4))).unwrap_or(0);
            out.push(Block { at, size, visits });
            at = at.saturating_add(size);
        }
        if at != end {
            let given = num(at.saturating_sub(base) as i64);
            let has = num(end.saturating_sub(base) as i64);
            let why = if t.missing_levels > 1 {
                cat(&[b"; ", &num(t.missing_levels as i64), b" level tables (<level>.tbl) were not found"])
            } else {
                cat(&[b" (tables of another game version, or a modded table?)"])
            };
            return Err(cat(&[b"the tables give ", &given, b" bytes of level data, the save has ", &has, &why]));
        }
        Ok(out)
    }

    fn bit(&self, at: usize, i: usize) -> bool {
        self.data.get(at.saturating_add(i / 8)).is_some_and(|b| b & (1 << (i % 8)) != 0)
    }
    fn put_bit(&mut self, at: usize, i: usize, on: bool) {
        if let Some(b) = self.data.get_mut(at.saturating_add(i / 8)) {
            let mask = 1u8 << (i % 8);
            if on { *b |= mask } else { *b &= !mask }
        }
    }
    pub fn flag(&self, block: &Block, i: usize) -> bool {
        self.bit(block.at, i)
    }
    pub(super) fn put_flag(&mut self, block: &Block, i: usize, on: bool) {
        self.put_bit(block.at, i, on)
    }
    /// Whether the quest is in the journal.
    pub fn quest(&self, i: usize) -> bool {
        let (at, _) = self.section(QUESTS);
        self.bit(at, i)
    }
    pub(super) fn drop_quest(&mut self, i: usize) {
        let (at, _) = self.section(QUESTS);
        self.put_bit(at, i, false)
    }
}

fn member(d: &[u8], at: usize, record: usize) -> Option<Member> {
    let hash = u32_at(d, at)?;
    let place = |stat: Stat| at.saturating_add(stat.offset());
    let mut equipment = [-1; 9];
    for (i, e) in equipment.iter_mut().enumerate() {
        *e = i32_at(d, at.saturating_add(4 + 0x6c).saturating_add(i.saturating_mul(4)))?;
    }
    Some(Member {
        record,
        at,
        hash,
        name: PARTY_NAMES.iter().copied().find(|n| name_hash(n.as_bytes()) == hash),
        level: i16_at(d, place(Stat::Level))?,
        xp: i32_at(d, place(Stat::Xp))?,
        hp: f32_at(d, place(Stat::Hp))?,
        max_hp: f32_at(d, place(Stat::MaxHp))?,
        ap: i16_at(d, place(Stat::Ap))?,
        max_ap: i16_at(d, place(Stat::MaxAp))?,
        skill_points: i32_at(d, place(Stat::SkillPoints)),
        dead: u32_at(d, at.saturating_add(4 + 0x1c))? & 0x80 != 0,
        skills: array(d, at.saturating_add(SKILLS_AT))?,
        equipment,
    })
}

/// How a member is called: the hero's name, or its number and name hash.
pub(super) fn member_label(m: &Member, i: usize) -> Text {
    match m.name {
        Some(n) => cat(&[n.as_bytes()]),
        None => cat(&[b"member ", &num(i as i64), b" (", &hex8(m.hash), b")"]),
    }
}
pub(super) fn is_hero(name: &[u8]) -> bool {
    PARTY_NAMES.iter().any(|n| super::text::same_name(n.as_bytes(), name))
}
