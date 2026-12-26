//! An opened save as a screen needs it: fields with names, limits and warnings, changed one by one, and the new save made of them.
//! The opened save itself is never changed.
use super::edit::{apply, check_description, check_whole, no_skill_points, stat_bytes, Edited, Op, OpKind};
use super::layout::{member_label, Block, Header, Member, Save, Stat, MAX_MEMBERS, SKILL_COUNT};
use super::tables::{ItemDef, Tables, LEVEL_COUNT, LEVEL_NAMES};
use super::text::{cat, digits, float_text, hex8, num, trim, usable_name, ByHash, Refused, Text};
use alloc::rc::Rc;
use alloc::vec::Vec;

/// One thing that can be changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Field {
    Description,
    Gold,
    /// A number of a party member (counted from 0, as in `Document::members`).
    Stat { member: usize, stat: Stat },
    /// The hundredths of a skill, 0 to 255.
    Skill { member: usize, id: usize },
    /// How many of an item type the party has, by its name hash.
    Item(u32),
    /// A story flag: 0 or 1.
    Flag { level: usize, index: usize },
}

/// The parts of a save, each a page or a list of the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    /// Description and gold.
    General,
    /// The numbers of a party member.
    Member(usize),
    Skills(usize),
    /// The items held, then the ones taken out.
    Inventory,
    /// The story flags of a level.
    Flags(usize),
}

/// What a field takes; `Document::set` keeps to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Text { max: usize },
    Whole { lo: i64, hi: i64 },
    /// A number with or without decimals, no exponent.
    Decimal,
    OnOff,
}

#[derive(Clone, Debug)]
pub struct FieldInfo {
    pub field: Field,
    /// Its name. For an item and a flag the name in the tables (items: English, `rs_localize_item_name` translates it).
    pub label: Text,
    /// As `set` takes it.
    pub value: Text,
    /// As the game shows it, where that differs: a skill of 15 is `1.5`, speed of 11 is `110%`.
    pub shown: Text,
    /// The opened save's value.
    pub before: Text,
    pub changed: bool,
    pub kind: Kind,
    /// Why it cannot be changed; None when it can.
    pub locked: Option<&'static str>,
    /// The value can be saved, but the game does not make such a value or does something else with it.
    pub warning: Option<&'static str>,
    pub help: &'static str,
}

#[derive(Clone, Debug)]
pub struct MemberInfo {
    pub label: Text,
    /// The number of its record among all living things of the save.
    pub record: usize,
    pub dead: bool,
    /// What is worn, by slot (the game's slot numbers); an item without a name by its hash. It cannot be changed here.
    pub equipment: [Option<Text>; 9],
}

#[derive(Clone, Debug)]
pub struct ItemChoice {
    pub hash: u32,
    pub name: Text,
    pub held: i64,
    /// More than one would become one when the game loads the save.
    pub only_one: bool,
}

pub const GOLD_LABEL: &str = "Party gold";
/// The highest level of a hero in the story (the game's xp_max_level).
const TOP_LEVEL: i64 = 50;
/// The skill whose value the game shows as a percentage.
const SPEED: usize = 2;
const NO_NAME: &str = "This item has no usable name in the game's tables.";
const NOT_A_TYPE: &str = "This save does not know this item type.";

#[derive(Clone)]
struct Row {
    hash: u32,
    count: i64,
}

#[derive(Clone)]
struct State {
    description: Text,
    gold: Text,
    /// By member, in the order of Stat::ALL.
    stats: Vec<Vec<Text>>,
    skills: Vec<[u8; SKILL_COUNT]>,
    /// One per item type held; the entries of a type added up.
    items: Vec<Row>,
    /// By level and flag; empty without usable tables.
    flags: Vec<Vec<bool>>,
}

impl State {
    fn stat(&self, member: usize, stat: Stat) -> Option<&Text> {
        self.stats.get(member)?.get(stat as usize)
    }
    fn skill(&self, member: usize, id: usize) -> Option<u8> {
        self.skills.get(member)?.get(id).copied()
    }
    fn flag(&self, level: usize, index: usize) -> Option<bool> {
        self.flags.get(level)?.get(index).copied()
    }
    fn held(&self, hash: u32) -> i64 {
        self.items.iter().find(|r| r.hash == hash).map_or(0, |r| r.count)
    }
    fn counts(&self) -> ByHash {
        let mut out = ByHash::default();
        for r in &self.items {
            out.set(r.hash, r.count);
        }
        out
    }
}

pub struct Document {
    save: Save,
    tables: Rc<Tables>,
    header: Header,
    party: Vec<Member>,
    types: Vec<u32>,
    known_types: ByHash,
    /// Entries of the inventory at 0 charges whose item has some.
    empty_items: usize,
    repair: bool,
    blocks: Result<Vec<Block>, Text>,
    before: State,
    now: State,
}

impl Document {
    /// Reads a save. The error text says what is wrong with it.
    pub fn open(bytes: Vec<u8>, tables: Rc<Tables>) -> Result<Document, Text> {
        let save = Save::from_bytes(bytes)?;
        let why = |part: &'static [u8]| move |e: Text| cat(&[part, b": ", &e]);
        let header = save.header();
        let inventory = save.inventory().map_err(why(b"inventory"))?;
        let types = save.item_types().map_err(why(b"item types"))?;
        let mut party = save.party().map_err(why(b"party"))?;
        party.truncate(MAX_MEMBERS);

        let mut items: Vec<Row> = Vec::new();
        let mut at = ByHash::default();
        for e in &inventory.entries {
            let row = at.get(e.hash).and_then(|i| items.get_mut(usize::try_from(i).ok()?));
            match row {
                Some(r) => r.count = r.count.saturating_add(e.count),
                None => {
                    at.set(e.hash, items.len() as i64);
                    items.push(Row { hash: e.hash, count: e.count });
                }
            }
        }
        let empty = |hash: u32| tables.item(hash).is_some_and(|d| d.charges > 0);
        let empty_items = inventory.entries.iter().filter(|e| e.charges == 0 && empty(e.hash)).count();

        let blocks = if tables.have_events {
            save.level_blocks(&tables)
        } else {
            Err(cat(&[b"events.tbl is not loaded (tables.vpp missing?)"]))
        };
        let mut flags = Vec::new();
        for (i, b) in blocks.as_deref().unwrap_or(&[]).iter().enumerate() {
            let n = tables.level(i).map_or(0, |l| l.flags.len());
            flags.push((0..n).map(|k| save.flag(b, k)).collect());
        }
        let mut description = header.description.clone();
        description.truncate(255);
        let before = State {
            description,
            gold: num(inventory.gold as i64),
            stats: party.iter().map(|m| Stat::ALL.iter().map(|s| stat_text(m, *s)).collect()).collect(),
            skills: party.iter().map(|m| m.skills).collect(),
            items,
            flags,
        };
        let mut known_types = ByHash::default();
        for t in &types {
            known_types.set(*t, 1);
        }
        Ok(Document {
            save,
            header,
            party,
            known_types,
            types,
            empty_items,
            repair: false,
            blocks,
            now: before.clone(),
            before,
            tables,
        })
    }

    pub fn save(&self) -> &Save {
        &self.save
    }
    /// The level and script the save was made in, the time, the description.
    pub fn header(&self) -> &Header {
        &self.header
    }
    pub fn tables(&self) -> &Tables {
        &self.tables
    }

    /// The living party members. A dead one has no numbers in the save and is not here.
    pub fn members(&self) -> Vec<MemberInfo> {
        let worn = |n: &i32| {
            let hash = *self.types.get(usize::try_from(*n).ok()?)?;
            Some(self.tables.item(hash).map_or_else(|| cat(&[b"item ", &hex8(hash)]), |d| d.name.clone()))
        };
        let info = |(i, m): (usize, &Member)| MemberInfo {
            label: member_label(m, i),
            record: m.record,
            dead: m.dead,
            equipment: m.equipment.each_ref().map(worn),
        };
        self.party.iter().enumerate().map(info).collect()
    }

    /// Why this save has no story flags to change; None when it has.
    pub fn no_flags_reason(&self) -> Option<&[u8]> {
        self.blocks.as_ref().err().map(|e| e.as_slice())
    }

    /// Every group that has something in it, in the order a screen shows them.
    pub fn groups(&self) -> Vec<Group> {
        let mut out = alloc::vec![Group::General];
        for m in 0..self.party.len() {
            out.push(Group::Member(m));
            out.push(Group::Skills(m));
        }
        out.push(Group::Inventory);
        out.extend((0..LEVEL_COUNT).filter(|l| self.now.flags.get(*l).is_some_and(|f| !f.is_empty())).map(Group::Flags));
        out
    }

    /// A heading for a group.
    pub fn group_label(&self, group: Group) -> Text {
        let member = |i: usize| self.party.get(i).map_or(Text::new(), |m| member_label(m, i));
        match group {
            Group::General => cat(&[b"Description and gold"]),
            Group::Member(i) => member(i),
            Group::Skills(i) => cat(&[&member(i), b": skills"]),
            Group::Inventory => cat(&[b"Inventory"]),
            Group::Flags(l) => LEVEL_NAMES.get(l).map_or(Text::new(), |n| cat(&[n.as_bytes()])),
        }
    }

    /// The fields of a group; empty for a group the save does not have.
    pub fn fields(&self, group: Group) -> Vec<FieldInfo> {
        let list: Vec<Field> = match group {
            Group::General => alloc::vec![Field::Description, Field::Gold],
            Group::Member(member) => Stat::ALL.iter().map(|stat| Field::Stat { member, stat: *stat }).collect(),
            Group::Skills(member) => (0..SKILL_COUNT).map(|id| Field::Skill { member, id }).collect(),
            Group::Inventory => {
                let (was, is) = (self.before.counts(), self.now.counts());
                let gone = self.before.items.iter().filter(|r| !is.has(r.hash));
                let rows = self.now.items.iter().chain(gone);
                return rows.map(|r| {
                    self.item_info(r.hash, is.get(r.hash).unwrap_or(0), was.get(r.hash).unwrap_or(0))
                }).collect();
            }
            Group::Flags(level) => {
                (0..self.now.flags.get(level).map_or(0, Vec::len)).map(|index| Field::Flag { level, index }).collect()
            }
        };
        list.into_iter().filter_map(|f| self.field(f)).collect()
    }

    /// One field; None when the save does not have it.
    pub fn field(&self, field: Field) -> Option<FieldInfo> {
        let (value, before) = (value_of(&self.now, field)?, value_of(&self.before, field)?);
        let mut info = FieldInfo {
            field,
            label: Text::new(),
            shown: value.clone(),
            changed: value != before,
            value,
            before,
            kind: Kind::OnOff,
            locked: None,
            warning: None,
            help: "",
        };
        match field {
            Field::Description => {
                info.label = cat(&[b"Description"]);
                info.kind = Kind::Text { max: 255 };
                info.help = "Shown on the Save and Load screens, up to 255 characters.";
            }
            Field::Gold => {
                info.label = cat(&[GOLD_LABEL.as_bytes()]);
                info.kind = Kind::Whole { lo: i32::MIN as i64, hi: i32::MAX as i64 };
                if info.value.starts_with(b"-") {
                    info.warning = Some("Less than nothing: the party cannot buy anything.");
                }
            }
            Field::Stat { member, stat } => {
                info.label = cat(&[stat.label().as_bytes()]);
                info.kind = match stat {
                    Stat::Hp | Stat::MaxHp => Kind::Decimal,
                    Stat::Level | Stat::Ap | Stat::MaxAp => Kind::Whole { lo: i16::MIN as i64, hi: i16::MAX as i64 },
                    Stat::Xp | Stat::SkillPoints => Kind::Whole { lo: i32::MIN as i64, hi: i32::MAX as i64 },
                };
                info.help = match stat {
                    Stat::Level => "A higher level does not bring the HP, AP or skill points of the levels in between.",
                    Stat::Hp | Stat::MaxHp => "May have decimals, for example 12.5.",
                    _ => "",
                };
                if stat == Stat::SkillPoints && self.party.get(member)?.skill_points.is_none() {
                    info.locked = Some("This save has no skill points for this party member.");
                }
                info.warning = stat_warning(stat, &info.value);
            }
            Field::Skill { id, .. } => {
                info.label = match self.tables.skill_names.get(id) {
                    Some(n) => {
                        let mut n = n.clone();
                        if let Some(c) = n.first_mut() {
                            c.make_ascii_uppercase();
                        }
                        n
                    }
                    None => cat(&[b"Skill ", &num(id as i64)]),
                };
                info.kind = Kind::Whole { lo: 0, hi: 255 };
                info.help = "10 is level 1.0 on the Character screen; for speed 10 is 100%.";
                let v = digits(&info.value).unwrap_or(0);
                info.shown = if id == SPEED {
                    cat(&[&num(v.saturating_mul(10)), b"%"])
                } else {
                    cat(&[&num(v / 10), b".", &num(v % 10)])
                };
                if id != SPEED && v > 100 {
                    info.warning = Some("Above 10.0, the most a hero can learn.");
                }
            }
            Field::Item(hash) => return Some(self.item_info(hash, self.now.held(hash), self.before.held(hash))),
            Field::Flag { level, index } => {
                info.label = match self.tables.level(level)?.flags.get(index)?.name.as_slice() {
                    b"" => cat(&[b"flag ", &num(index as i64)]),
                    name => name.to_vec(),
                };
                info.help = "Setting a flag that ends a quest also takes that quest out of the journal, as the game does.";
                if self.flag_name(level, index).is_none() {
                    info.locked = Some("This flag has no usable name in the game's tables.");
                }
            }
        }
        Some(info)
    }

    fn item_info(&self, hash: u32, value: i64, before: i64) -> FieldInfo {
        let def = self.tables.item(hash);
        let one = def.is_some_and(|d| d.charges > 1);
        FieldInfo {
            field: Field::Item(hash),
            label: def.map_or_else(|| cat(&[b"item ", &hex8(hash)]), |d| d.name.clone()),
            value: num(value),
            shown: num(value),
            before: num(before),
            changed: value != before,
            kind: Kind::Whole { lo: 0, hi: i32::MAX as i64 },
            locked: self.item_name(hash).err(),
            warning: if one && value > 1 {
                Some("An item of several charges does not stack: the party gets one.")
            } else {
                None
            },
            help: "0 takes the item out.",
        }
    }

    /// The item types that can be added: those the save knows, each once, in the save's order.
    pub fn addable_items(&self) -> Vec<ItemChoice> {
        let held = self.now.counts();
        let mut seen = ByHash::default();
        let choice = |hash: &u32| {
            let d = self.item_name(*hash).ok().filter(|_| seen.set(*hash, 1))?;
            let held = held.get(*hash).unwrap_or(0);
            Some(ItemChoice { hash: *hash, name: d.name.clone(), held, only_one: d.charges > 1 })
        };
        self.types.iter().filter_map(choice).collect()
    }

    /// The item when an edit can name it, else why not.
    fn item_name(&self, hash: u32) -> Result<&ItemDef, &'static str> {
        if !self.known_types.has(hash) {
            return Err(NOT_A_TYPE);
        }
        self.tables.item(hash).filter(|d| usable_name(&d.name)).ok_or(NO_NAME)
    }
    fn flag_name(&self, level: usize, index: usize) -> Option<&Text> {
        self.tables.level(level)?.flags.get(index).map(|f| &f.name).filter(|n| usable_name(n))
    }

    /// Changes a field after checking the text. A refusal changes nothing.
    pub fn set(&mut self, field: Field, text: &[u8]) -> Result<(), Refused> {
        let missing = || Refused::same(cat(&[b"This save does not have this field."]));
        match field {
            Field::Description => {
                check_description(text)?;
                self.now.description = text.to_vec();
            }
            Field::Gold => {
                check_whole("gold", "Gold", text, i32::MIN as i64, i32::MAX as i64)?;
                self.now.gold = text.to_vec();
            }
            Field::Stat { member, stat } => {
                let m = self.party.get(member).ok_or_else(missing)?;
                stat_bytes(stat, text)?;
                if stat == Stat::SkillPoints && m.skill_points.is_none() {
                    return Err(no_skill_points());
                }
                *self.now.stats.get_mut(member).and_then(|s| s.get_mut(stat as usize)).ok_or_else(missing)? = text.to_vec();
            }
            Field::Skill { member, id } => {
                let slot = self.now.skills.get_mut(member).and_then(|s| s.get_mut(id)).ok_or_else(missing)?;
                let v = digits(trim(text)).and_then(|v| u8::try_from(v).ok());
                *slot = v.ok_or_else(|| Refused::same(cat(&[b"A skill value is a whole number from 0 to 255."])))?;
            }
            Field::Item(hash) => {
                let n = digits(trim(text)).filter(|n| *n <= i32::MAX as i64);
                self.set_item(hash, n.ok_or_else(|| Refused::same(cat(&[b"A count is a whole number from 0 to 2147483647."])))?)?;
            }
            Field::Flag { level, index } => {
                let on = match text {
                    b"0" => false,
                    b"1" => true,
                    _ => return Err(Refused::same(cat(&[b"A flag is 0 or 1."]))),
                };
                let nameless = self.flag_name(level, index).is_none();
                let slot = self.now.flags.get_mut(level).and_then(|f| f.get_mut(index)).ok_or_else(missing)?;
                if nameless {
                    let level = LEVEL_NAMES.get(level).map_or("", |n| n);
                    return Err(Refused::same(cat(&[
                        b"flag ", &num(index as i64), b" of level ", level.as_bytes(),
                        b" cannot be named for the editor (empty or repeated name)",
                    ])));
                }
                *slot = on;
            }
        }
        Ok(())
    }

    fn check_item(&self, hash: u32) -> Result<(), Refused> {
        self.item_name(hash).map(|_| ()).map_err(|why| {
            let engine = cat(&[b"item ", &hex8(hash), b" has no usable name in the tables, so its count cannot be changed"]);
            Refused::new(engine, cat(&[why.as_bytes()]))
        })
    }

    fn set_item(&mut self, hash: u32, count: i64) -> Result<(), Refused> {
        self.check_item(hash)?;
        if count == 0 {
            self.now.items.retain(|r| r.hash != hash);
        } else if let Some(r) = self.now.items.iter_mut().find(|r| r.hash == hash) {
            r.count = count;
        } else {
            self.now.items.push(Row { hash, count });
        }
        Ok(())
    }

    /// More of an item, held or new.
    pub fn add_item(&mut self, hash: u32, count: i64) -> Result<(), Refused> {
        if !(1..=i32::MAX as i64).contains(&count) {
            return Err(Refused::same(cat(&[b"The number to add is a whole number from 1 to 2147483647."])));
        }
        self.check_item(hash)?;
        let total = self.now.held(hash).saturating_add(count);
        if !(0..=i32::MAX as i64).contains(&total) {
            return Err(Refused::same(cat(&[b"Cannot add that many (a count is at most 2147483647)."])));
        }
        self.set_item(hash, total)
    }

    /// Entries whose item has charges but which are at 0, so that the game will not use them: editors before 2026-11-08 wrote such.
    pub fn items_without_charges(&self) -> usize {
        self.empty_items
    }
    /// Gives those items their full charges in the new save.
    pub fn repair_charges(&mut self, on: bool) {
        self.repair = on && self.empty_items > 0;
    }

    /// Back to the opened save.
    pub fn revert(&mut self) {
        self.now = self.before.clone();
        self.repair = false;
    }

    /// The edits so far: description, gold, each member's numbers and skills, item counts, story flags.
    pub fn ops(&self) -> Vec<Op> {
        let (a, b) = (&self.before, &self.now);
        let mut out = Vec::new();
        let mut push = |kind: OpKind, value: Text| out.push(Op { kind, value });
        if a.description != b.description {
            push(OpKind::Desc, b.description.clone());
        }
        if a.gold != b.gold {
            push(OpKind::Gold, b.gold.clone());
        }
        for m in 0..self.party.len() {
            let mut edits = Vec::new();
            for stat in Stat::ALL {
                if let Some(v) = b.stat(m, stat).filter(|v| a.stat(m, stat) != Some(*v)) {
                    edits.push((OpKind::Stat(stat), v.clone()));
                }
            }
            for id in 0..SKILL_COUNT {
                if let Some(v) = b.skill(m, id).filter(|v| a.skill(m, id) != Some(*v)) {
                    edits.push((OpKind::Skill, cat(&[&num(id as i64), b"=", &num(v as i64)])));
                }
            }
            if !edits.is_empty() {
                push(OpKind::Member, num(m as i64));
            }
            for (kind, value) in edits {
                push(kind, value);
            }
        }
        // The save's own items in their order, then the new ones.
        let (was, is) = (a.counts(), b.counts());
        let new = b.items.iter().filter(|r| !was.has(r.hash));
        for r in a.items.iter().chain(new) {
            let count = is.get(r.hash).unwrap_or(0);
            if was.get(r.hash).unwrap_or(0) != count {
                if let Ok(d) = self.item_name(r.hash) {
                    push(OpKind::SetItemCount, cat(&[&d.name, b"=", &num(count)]));
                }
            }
        }
        for (level, flags) in b.flags.iter().enumerate() {
            for (index, on) in flags.iter().enumerate() {
                if a.flag(level, index) == Some(*on) {
                    continue;
                }
                if let Some(name) = self.flag_name(level, index) {
                    push(OpKind::Flag, cat(&[&num(level as i64), b":", name, b"=", &num(*on as i64)]));
                }
            }
        }
        if self.repair {
            push(OpKind::FixCharges, Text::new());
        }
        out
    }

    /// The fields whose value is another than the opened save's, in the order of `ops`.
    pub fn changed_fields(&self) -> Vec<Field> {
        let (a, b) = (&self.before, &self.now);
        let mut out = Vec::new();
        if a.description != b.description {
            out.push(Field::Description);
        }
        if a.gold != b.gold {
            out.push(Field::Gold);
        }
        for member in 0..self.party.len() {
            out.extend(Stat::ALL.into_iter().filter(|s| a.stat(member, *s) != b.stat(member, *s)).map(|stat| Field::Stat { member, stat }));
            out.extend((0..SKILL_COUNT).filter(|id| a.skill(member, *id) != b.skill(member, *id)).map(|id| Field::Skill { member, id }));
        }
        let (was, is) = (a.counts(), b.counts());
        let new = b.items.iter().filter(|r| !was.has(r.hash));
        let other = |r: &&Row| was.get(r.hash).unwrap_or(0) != is.get(r.hash).unwrap_or(0);
        out.extend(a.items.iter().chain(new).filter(other).map(|r| Field::Item(r.hash)));
        for level in 0..b.flags.len() {
            let n = b.flags.get(level).map_or(0, Vec::len);
            out.extend((0..n).filter(|i| a.flag(level, *i) != b.flag(level, *i)).map(|index| Field::Flag { level, index }));
        }
        out
    }

    /// How many changes a new save would have.
    pub fn changes(&self) -> usize {
        self.ops().iter().filter(|o| o.kind != OpKind::Member).count()
    }

    /// The new save, to be written to a new file. The document stays as it is.
    pub fn build(&self) -> Result<Edited, Refused> {
        let ops = self.ops();
        if ops.is_empty() {
            return Err(Refused::same(cat(&[b"there are no changes to save"])));
        }
        apply(&self.save, &self.tables, &ops)
    }
}

fn stat_text(m: &Member, stat: Stat) -> Text {
    match stat {
        Stat::Level => num(m.level as i64),
        Stat::Xp => num(m.xp as i64),
        Stat::Hp => float_text(m.hp),
        Stat::MaxHp => float_text(m.max_hp),
        Stat::Ap => num(m.ap as i64),
        Stat::MaxAp => num(m.max_ap as i64),
        Stat::SkillPoints => num(m.skill_points.unwrap_or(0) as i64),
    }
}

fn value_of(s: &State, field: Field) -> Option<Text> {
    match field {
        Field::Description => Some(s.description.clone()),
        Field::Gold => Some(s.gold.clone()),
        Field::Stat { member, stat } => s.stat(member, stat).cloned(),
        Field::Skill { member, id } => s.skill(member, id).map(|v| num(v as i64)),
        Field::Item(hash) => Some(num(s.held(hash))),
        Field::Flag { level, index } => s.flag(level, index).map(|v| num(v as i64)),
    }
}

fn stat_warning(stat: Stat, v: &[u8]) -> Option<&'static str> {
    let below = |lo: f64| super::text::decimal(v).is_some_and(|n| n < lo);
    match stat {
        Stat::Level if below(1.0) || !below(TOP_LEVEL as f64 + 1.0) => Some("Heroes have level 1 to 50 in the story."),
        Stat::Hp | Stat::MaxHp if !below(0.0) && super::text::decimal(v) != Some(0.0) => None,
        Stat::Hp | Stat::MaxHp => Some("A living hero has more than 0."),
        Stat::Xp | Stat::Ap | Stat::MaxAp | Stat::SkillPoints if below(0.0) => Some("The game never makes this less than 0."),
        _ => None,
    }
}
