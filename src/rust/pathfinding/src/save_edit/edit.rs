//! The edits, as the options of the command line (`tools/savedit.mjs`, `saveedit.exe`): a kind and a text. A list is applied in
//! order, all or nothing, on a copy. The screen's `Document` makes such a list from what the player changed.
use super::layout::{is_hero, Block, Entry, Member, Save, Stat, DESCRIPTION, DESCRIPTION_ROOM, SKILL_COUNT};
use super::tables::{find_level, Tables, LEVEL_COUNT, LEVEL_NAMES};
use super::text::{cat, decimal, digits, has_line_end, hex8, lower, name_hash, num, trim, whole, Refused, Text};
use alloc::vec::Vec;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpKind {
    /// The description on the Load screen, up to 255 characters.
    Desc,
    Gold,
    /// `Name` or `Name=N`.
    AddItem,
    /// `Name` (all of them) or `Name=N`.
    RemoveItem,
    /// `Name=N`.
    SetItemCount,
    /// `LEVEL:NAME=0` or `=1`; the level by name or number.
    Flag,
    /// Which party member the next edits are for: a number or a name.
    Member,
    Stat(Stat),
    /// `ID=VALUE`.
    Skill,
    /// No value: gives items at 0 charges their full charges (saves edited before 2026-11-08).
    FixCharges,
}

impl OpKind {
    pub const ALL: [OpKind; 16] = [
        OpKind::Desc, OpKind::Gold, OpKind::AddItem, OpKind::RemoveItem, OpKind::SetItemCount, OpKind::Flag, OpKind::Member,
        OpKind::Stat(Stat::Level), OpKind::Stat(Stat::Xp), OpKind::Stat(Stat::Hp), OpKind::Stat(Stat::MaxHp), OpKind::Stat(Stat::Ap),
        OpKind::Stat(Stat::MaxAp), OpKind::Stat(Stat::SkillPoints), OpKind::Skill, OpKind::FixCharges,
    ];
    /// The option of the command line, without its dashes.
    pub fn name(self) -> &'static str {
        match self {
            OpKind::Desc => "desc",
            OpKind::Gold => "gold",
            OpKind::AddItem => "add-item",
            OpKind::RemoveItem => "remove-item",
            OpKind::SetItemCount => "set-item-count",
            OpKind::Flag => "flag",
            OpKind::Member => "member",
            OpKind::Stat(Stat::Level) => "level",
            OpKind::Stat(Stat::Xp) => "xp",
            OpKind::Stat(Stat::Hp) => "hp",
            OpKind::Stat(Stat::MaxHp) => "maxhp",
            OpKind::Stat(Stat::Ap) => "ap",
            OpKind::Stat(Stat::MaxAp) => "maxap",
            OpKind::Stat(Stat::SkillPoints) => "skillpoints",
            OpKind::Skill => "skill",
            OpKind::FixCharges => "fix-charges",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Op {
    pub kind: OpKind,
    pub value: Text,
}

/// The new save and one line per change.
#[derive(Clone, Debug)]
pub struct Edited {
    pub save: Save,
    pub log: Vec<Text>,
}

type Outcome<T> = Result<T, Refused>;

fn refuse<T>(parts: &[&[u8]]) -> Outcome<T> {
    Err(Refused::same(cat(parts)))
}

/// A whole number within limits. `label` is what the player calls it.
pub(super) fn check_whole(option: &str, label: &str, v: &[u8], lo: i64, hi: i64) -> Outcome<i64> {
    match whole(v) {
        Some(n) if (lo..=hi).contains(&n) => Ok(n),
        _ => {
            let range = cat(&[&num(lo), b" to ", &num(hi)]);
            Err(Refused::new(
                cat(&[b"--", option.as_bytes(), b" needs a whole number from ", &range, b", not \"", v, b"\""]),
                cat(&[label.as_bytes(), b" must be a whole number from ", &range, b"."]),
            ))
        }
    }
}

/// The bytes a stat's text becomes in the save.
pub(super) fn stat_bytes(stat: Stat, v: &[u8]) -> Outcome<Vec<u8>> {
    let option = OpKind::Stat(stat).name();
    match stat {
        Stat::Hp | Stat::MaxHp => {
            let Some(n) = decimal(v) else {
                return Err(Refused::new(
                    cat(&[b"--", option.as_bytes(), b" needs a number, not \"", v, b"\""]),
                    cat(&[stat.label().as_bytes(), b" must be a number, for example 120 or 12.5."]),
                ));
            };
            let f = n as f32;
            if !f.is_finite() {
                // The C engine writes infinity here.
                return Err(Refused::new(
                    cat(&[b"--", option.as_bytes(), b": \"", v, b"\" is too large for the save"]),
                    cat(&[stat.label().as_bytes(), b": this number is too large."]),
                ));
            }
            Ok(f.to_le_bytes().to_vec())
        }
        Stat::Level | Stat::Ap | Stat::MaxAp => {
            let n = check_whole(option, stat.label(), v, i16::MIN as i64, i16::MAX as i64)?;
            Ok((n as i16).to_le_bytes().to_vec())
        }
        Stat::Xp | Stat::SkillPoints => {
            let n = check_whole(option, stat.label(), v, i32::MIN as i64, i32::MAX as i64)?;
            Ok((n as i32).to_le_bytes().to_vec())
        }
    }
}

pub(super) fn check_description(v: &[u8]) -> Outcome<()> {
    if v.len() >= DESCRIPTION_ROOM {
        return Err(Refused::new(
            cat(&[b"--desc is longer than 255 characters"]),
            cat(&[b"The description can have at most 255 characters."]),
        ));
    }
    if v.contains(&0) {
        return refuse(&[b"The description cannot contain a zero character."]);
    }
    Ok(())
}

pub(super) fn no_skill_points() -> Refused {
    Refused::new(
        cat(&[b"--skillpoints: the member record runs past the end of the file"]),
        cat(&[b"This save has no skill points for this party member."]),
    )
}

struct Work<'a> {
    save: Save,
    t: &'a Tables,
    log: Vec<Text>,
    types: Vec<u32>,
    /// Before the edits.
    gold: i32,
    entries: Vec<Entry>,
    entries_changed: bool,
    party: Vec<Member>,
    member: usize,
    /// Numbers and skills already set, by member: each only once.
    seen: Vec<(usize, OpKind, usize)>,
    blocks: Option<Vec<Block>>,
}

/// Applies the edits to a copy of the save.
pub fn apply(save: &Save, t: &Tables, ops: &[Op]) -> Outcome<Edited> {
    if ops.iter().all(|o| o.kind == OpKind::Member) {
        return refuse(&[b"no edits given"]);
    }
    let (mut desc, mut gold) = (false, false);
    for o in ops {
        let before = match o.kind {
            OpKind::Desc => &mut desc,
            OpKind::Gold => &mut gold,
            _ => continue,
        };
        if core::mem::replace(before, true) {
            return refuse(&[b"--", o.kind.name().as_bytes(), b" given twice"]);
        }
    }
    let types = save.item_types().map_err(Refused::same)?;
    let inventory = save.inventory().map_err(Refused::same)?;
    let mut w = Work {
        save: save.clone(),
        t,
        log: Vec::new(),
        types,
        gold: inventory.gold,
        entries: inventory.entries,
        entries_changed: false,
        // Without a readable party only the edits of members are refused.
        party: save.party().unwrap_or_default(),
        member: 0,
        seen: Vec::new(),
        blocks: None,
    };
    for o in ops {
        w.one(o)?;
    }
    if w.entries_changed {
        w.save.put_inventory(&w.entries).map_err(Refused::same)?;
    }
    Ok(Edited { save: w.save, log: w.log })
}

impl Work<'_> {
    fn say(&mut self, parts: &[&[u8]]) {
        self.log.push(cat(parts));
    }

    fn one(&mut self, o: &Op) -> Outcome<()> {
        let v = o.value.as_slice();
        match o.kind {
            OpKind::Desc => {
                check_description(v)?;
                let mut room = v.to_vec();
                room.resize(DESCRIPTION_ROOM, 0);
                let ok = self.save.put(DESCRIPTION, &room);
                written(ok)?;
                self.say(&[b"description = \"", v, b"\""]);
            }
            OpKind::Gold => {
                let gold = check_whole("gold", "Gold", v, i32::MIN as i64, i32::MAX as i64)?;
                let ok = self.save.put_gold(gold as i32);
                written(ok)?;
                self.say(&[b"gold ", &num(self.gold as i64), b" -> ", &num(gold)]);
            }
            OpKind::AddItem => self.add_item(v)?,
            OpKind::RemoveItem => self.remove_item(v)?,
            OpKind::SetItemCount => self.set_item_count(v)?,
            OpKind::FixCharges => self.fix_charges()?,
            OpKind::Flag => self.flag(v)?,
            OpKind::Member => self.pick_member(v)?,
            OpKind::Stat(stat) => self.stat(stat, v)?,
            OpKind::Skill => self.skill(v)?,
        }
        Ok(())
    }

    // ---- items --------------------------------------------------------------------------------------------------------

    /// `Name` or `Name=N`: the type's hash, the number, the name to show.
    fn item<'v>(&self, option: &str, v: &'v [u8], need: bool, lo: i64) -> Outcome<(u32, Option<i64>, Text)> {
        let o = option.as_bytes();
        if has_line_end(v) {
            return refuse(&[b"--", o, b": \"", v, b"\" is not an item argument"]);
        }
        let mut name: &'v [u8] = v;
        let mut count = None;
        if let Some(eq) = v.iter().rposition(|c| *c == b'=') {
            let after = v.get(eq.saturating_add(1)..).unwrap_or(&[]);
            if whole(after).is_some() {
                name = v.get(..eq).unwrap_or(&[]);
                count = Some(after);
            }
        }
        let name = trim(name);
        if name.is_empty() {
            return refuse(&[b"--", o, b" needs an item name"]);
        }
        if need && count.is_none() {
            return refuse(&[b"--", o, b" needs Name=N"]);
        }
        let count = match count {
            Some(n) => Some(check_whole(option, "The number", n, lo, i32::MAX as i64)?),
            None => None,
        };
        let hash = name_hash(name);
        if !self.types.contains(&hash) {
            let hint = self.similar(name);
            return Err(Refused::new(
                cat(&[
                    b"--", o, b": unknown item \"", name, b"\" (hash ", &hex8(hash), b" is not an item type of this save)", &hint,
                ]),
                cat(&[b"This save does not know the item \"", name, b"\"."]),
            ));
        }
        let label = self.t.item(hash).map_or_else(|| name.to_vec(), |d| d.name.clone());
        Ok((hash, count, label))
    }

    fn similar(&self, name: &[u8]) -> Text {
        if !self.t.have_items() {
            return cat(&[b" (items.tbl not loaded, so no suggestions)"]);
        }
        let want: Text = name.iter().map(|c| lower(*c)).collect();
        let has = |n: &[u8]| {
            let n: Text = n.iter().map(|c| lower(*c)).collect();
            want.is_empty() || n.windows(want.len()).any(|w| w == want.as_slice())
        };
        let mut out = Text::new();
        for d in self.t.items().iter().filter(|d| has(&d.name)).take(6) {
            out.extend_from_slice(if out.is_empty() { b"; similar names: " } else { b", " });
            out.extend_from_slice(&d.name);
        }
        out
    }

    /// The charges a new entry gets: all of them; -1 when the tables do not say (the game then gives it all of them).
    fn full_charges(&self, hash: u32) -> i32 {
        self.t.item(hash).map_or(-1, |d| d.charges)
    }
    /// An item of more than one charge never stacks: the game makes its count 1 when it loads the save.
    fn never_stacks(&self, hash: u32) -> bool {
        self.full_charges(hash) > 1
    }
    fn held(&self, hash: u32) -> i64 {
        self.entries.iter().filter(|e| e.hash == hash).fold(0i64, |a, e| a.saturating_add(e.count))
    }
    fn not_stacking(&self, hash: u32, asked: i64) -> Text {
        cat(&[b" (an item of ", &num(self.full_charges(hash) as i64), b" charges does not stack: 1, not ", &num(asked), b")"])
    }

    fn add_item(&mut self, v: &[u8]) -> Outcome<()> {
        let (hash, count, label) = self.item("add-item", v, false, 1)?;
        let asked = count.unwrap_or(1);
        let one = self.never_stacks(hash) && asked != 1;
        let count = if one { 1 } else { asked };
        self.entries.push(Entry { hash, count, charges: self.full_charges(hash) });
        self.entries_changed = true;
        let note = if one { self.not_stacking(hash, asked) } else { Text::new() };
        self.say(&[b"added ", &num(count), b" x \"", &label, b"\" (hash ", &hex8(hash), b") to the party inventory", &note]);
        Ok(())
    }

    fn remove_item(&mut self, v: &[u8]) -> Outcome<()> {
        let (hash, count, label) = self.item("remove-item", v, false, 1)?;
        let have = self.held(hash);
        if have == 0 {
            return refuse(&[b"--remove-item: the party has no \"", &label, b"\""]);
        }
        let mut left = count.unwrap_or(have);
        if left > have {
            return refuse(&[b"--remove-item: the party has only ", &num(have), b" x \"", &label, b"\""]);
        }
        let removed = left;
        // From the last entry back.
        for e in self.entries.iter_mut().rev() {
            if left <= 0 {
                break;
            }
            if e.hash == hash {
                let take = left.min(e.count);
                e.count = e.count.saturating_sub(take);
                left = left.saturating_sub(take);
                if e.count <= 0 {
                    e.count = GONE;
                }
            }
        }
        self.entries.retain(|e| e.count != GONE);
        self.entries_changed = true;
        self.say(&[
            b"removed ", &num(removed), b" x \"", &label, b"\" (", &num(have), b" -> ", &num(have.saturating_sub(removed)), b")",
        ]);
        Ok(())
    }

    fn set_item_count(&mut self, v: &[u8]) -> Outcome<()> {
        let (hash, count, label) = self.item("set-item-count", v, true, 0)?;
        let asked = count.unwrap_or(0);
        let have = self.held(hash);
        let count = if self.never_stacks(hash) { asked.min(1) } else { asked };
        let full = self.full_charges(hash);
        if count == 0 {
            self.entries.retain(|e| e.hash != hash);
        } else {
            // The first entry takes the whole count, the others of the type go.
            let mut first = true;
            self.entries.retain_mut(|e| {
                if e.hash != hash {
                    return true;
                }
                if !first {
                    return false;
                }
                first = false;
                e.count = count;
                if e.charges == 0 && full > 0 {
                    e.charges = full;
                }
                true
            });
            if first {
                self.entries.push(Entry { hash, count, charges: full });
            }
        }
        self.entries_changed = true;
        let note = if count != asked { self.not_stacking(hash, asked) } else { Text::new() };
        self.say(&[b"\"", &label, b"\" count ", &num(have), b" -> ", &num(count), &note]);
        Ok(())
    }

    fn fix_charges(&mut self) -> Outcome<()> {
        if !self.t.have_items() {
            return refuse(&[b"--fix-charges needs items.tbl (the items' charges)"]);
        }
        let t = self.t;
        let mut fixed = false;
        for e in self.entries.iter_mut() {
            let Some(d) = t.item(e.hash).filter(|d| d.charges > 0 && e.charges == 0) else { continue };
            let was = e.count;
            e.charges = d.charges;
            let mut line = cat(&[b"\"", &d.name, b"\": charges 0 -> ", &num(d.charges as i64)]);
            if d.charges > 1 && was != 1 {
                e.count = 1;
                line.extend(cat(&[b", count ", &num(was), b" -> 1 (does not stack)"]));
            }
            self.log.push(line);
            fixed = true;
        }
        if fixed {
            self.entries_changed = true;
        } else {
            self.say(&[b"no item at 0 charges"]);
        }
        Ok(())
    }

    // ---- story flags --------------------------------------------------------------------------------------------------

    fn flag(&mut self, v: &[u8]) -> Outcome<()> {
        let Some((level_text, name, on)) = flag_option(v) else {
            return refuse(&[b"--flag needs LEVEL:NAME=0 or LEVEL:NAME=1, not \"", v, b"\""]);
        };
        let Some(level) = find_level(trim(level_text)) else {
            return refuse(&[b"--flag: unknown level \"", level_text, b"\""]);
        };
        if self.blocks.is_none() {
            let blocks = self.save.level_blocks(self.t);
            self.blocks = Some(blocks.map_err(|why| {
                Refused::same(cat(&[b"--flag: cannot place story flags safely: ", &why]))
            })?);
        }
        let name = trim(name);
        let hash = name_hash(name);
        let t = self.t;
        let find = |l: usize| t.level(l).and_then(|l| l.flags.iter().position(|f| f.hash == hash));
        let level_name = |l: usize| LEVEL_NAMES.get(l).map_or(&b""[..], |n| n.as_bytes());
        let block = self.blocks.as_ref().and_then(|b| b.get(level).copied());
        let (Some(i), Some(block)) = (find(level), block) else {
            let other = (0..LEVEL_COUNT).find(|l| find(*l).is_some());
            let why = match other {
                Some(l) => cat(&[b"; it belongs to level ", level_name(l)]),
                None => cat(&[b" (not in events.tbl)"]),
            };
            return refuse(&[b"--flag: level ", level_name(level), b" has no flag \"", name, b"\"", &why]);
        };
        let old = self.save.flag(&block, i);
        self.save.put_flag(&block, i, on);
        let shown = t.level(level).and_then(|l| l.flags.get(i)).map_or(name, |f| f.name.as_slice());
        self.say(&[
            b"flag ", level_name(level), b":", shown, b" ", &num(old as i64), b" -> ", &num(on as i64),
        ]);
        if on {
            // As the game's quest_evaluate when the flag is set.
            for (q, quest) in t.quests.iter().enumerate() {
                if quest.ended_by == Some(hash) && self.save.quest(q) {
                    self.save.drop_quest(q);
                    self.say(&[b"  journal quest \"", &quest.name, b"\" removed (its +Invalidate: flag, as quest_evaluate does)"]);
                }
            }
        }
        Ok(())
    }

    // ---- the party ----------------------------------------------------------------------------------------------------

    fn current(&self) -> Outcome<Member> {
        match self.party.get(self.member) {
            Some(m) => Ok(m.clone()),
            None => refuse(&[
                b"party member ", &num(self.member as i64), b" not found (", &num(self.party.len() as i64), b" in this save)",
            ]),
        }
    }

    fn pick_member(&mut self, v: &[u8]) -> Outcome<()> {
        if let Some(n) = digits(v) {
            self.member = usize::try_from(n.min(i32::MAX as i64)).unwrap_or(usize::MAX);
        } else {
            let hash = name_hash(v);
            match self.party.iter().position(|m| m.hash == hash) {
                Some(i) if is_hero(v) => self.member = i,
                _ => return refuse(&[b"--member: no party member named \"", v, b"\" in this save"]),
            }
        }
        self.current().map(|_| ())
    }

    fn once(&mut self, kind: OpKind, id: usize) -> bool {
        let key = (self.member, kind, id);
        let new = !self.seen.contains(&key);
        if new {
            self.seen.push(key);
        }
        new
    }

    fn stat(&mut self, stat: Stat, v: &[u8]) -> Outcome<()> {
        let kind = OpKind::Stat(stat);
        let option = kind.name().as_bytes();
        let m = self.current()?;
        if !self.once(kind, 0) {
            return refuse(&[b"--", option, b" given twice for member ", &num(self.member as i64)]);
        }
        let bytes = stat_bytes(stat, v)?;
        if stat == Stat::SkillPoints && m.skill_points.is_none() {
            return Err(no_skill_points());
        }
        let ok = self.save.put_stat(&m, stat, &bytes);
        written(ok)?;
        self.say(&[b"member ", &num(self.member as i64), b" ", option, b" = ", v]);
        Ok(())
    }

    fn skill(&mut self, v: &[u8]) -> Outcome<()> {
        let m = self.current()?;
        let Some((id, value)) = skill_option(v) else {
            return refuse(&[b"--skill needs ID=VALUE with ID 0-35 and VALUE 0-255"]);
        };
        if !self.once(OpKind::Skill, id) {
            return refuse(&[b"--skill ", &num(id as i64), b" given twice for member ", &num(self.member as i64)]);
        }
        let old = m.skills.get(id).copied().unwrap_or(0);
        let ok = self.save.put_skill(&m, id, value);
        written(ok)?;
        self.say(&[
            b"member ", &num(self.member as i64), b" skill 0x", alloc::format!("{id:x}").as_bytes(), b" ", &num(old as i64), b" -> ",
            &num(value as i64),
        ]);
        Ok(())
    }
}

/// Every place was read before it is written, so false does not happen; if it did, nothing would be saved.
fn written(ok: bool) -> Outcome<()> {
    if ok { Ok(()) } else { refuse(&[b"internal: a place outside the save"]) }
}

/// Marks an entry for removal; no count from a save or an option is as small.
const GONE: i64 = i64::MIN;

/// `LEVEL:NAME=0` or `=1`: everything up to the first colon, the rest, the value.
fn flag_option(v: &[u8]) -> Option<(&[u8], &[u8], bool)> {
    let colon = v.iter().position(|c| *c == b':')?;
    let level = v.get(..colon)?;
    let (name, on) = match v.get(colon.checked_add(1)?..)? {
        [name @ .., b'=', b'0'] => (name, false),
        [name @ .., b'=', b'1'] => (name, true),
        _ => return None,
    };
    if level.is_empty() || name.is_empty() || has_line_end(name) {
        return None;
    }
    Some((level, name, on))
}

fn skill_option(v: &[u8]) -> Option<(usize, u8)> {
    let mut parts = v.splitn(2, |c| *c == b'=');
    let id = usize::try_from(digits(parts.next()?)?).ok().filter(|id| *id < SKILL_COUNT)?;
    let value = u8::try_from(digits(parts.next()?)?).ok()?;
    Some((id, value))
}
