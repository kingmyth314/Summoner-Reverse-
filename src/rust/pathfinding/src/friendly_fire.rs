//! Friendly fire (round 19, 2026-12-25, src/rust/notes/r19-skirmish.md): whom spells reach on the caster's own side. One choice for the story game
//! (`[Game] FriendlyFire=Original|Off|On`, summonerfix.ini) and one for a battle (its setup, which wins while the battle runs). Not in the original.
//!
//! * Original: the game's own rules, nothing here acts.
//! * Off: nothing that the party or its allies (team 0) cast hurts their own side, walls of fire included.
//! * On: a curse or an inferno reaches everyone in its range but the caster, the townspeople (type 4) and neutrals, whoever casts it. It has room
//!   for six: the nearest six. The other area spells (walls, blizzard, a fireball's fire, meteors, Laharah's scream) reach both sides already.
//!
//! Nobody changes sides: `retaliate_on_hit` asks is_enemy before it turns on whoever hit.

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum FriendlyFire {
    #[default]
    Original,
    Off,
    On,
}

pub const CHOICES: [FriendlyFire; 3] = [FriendlyFire::Original, FriendlyFire::Off, FriendlyFire::On];
/// The room of a spell area (FX_HIT_HANDLES).
pub const SLOTS: usize = 6;

impl FriendlyFire {
    /// As it is written in summonerfix.ini and in a setup.
    pub fn name(self) -> &'static str {
        match self {
            FriendlyFire::Original => "Original",
            FriendlyFire::Off => "Off",
            FriendlyFire::On => "On",
        }
    }
    pub fn parse(s: &str) -> Option<FriendlyFire> {
        CHOICES.into_iter().find(|c| c.name().eq_ignore_ascii_case(s.trim()))
    }
}

/// What the rule asks about a character.
#[derive(Clone, Copy, Debug)]
pub struct Who {
    pub kind: i32,
    pub team: i32,
    pub alive: bool,
    pub ice_coffin: bool,
}
const PARTY_TEAM: i32 = 0;
/// The game's meteor storm leaves this team out too (spell_spawn_creature).
const NEUTRAL_TEAM: i32 = 1;

/// Is a character spared by what `by` (a team) does to it? A friend in an ice coffin is not: hitting the ice sets them free.
pub fn is_spared(choice: FriendlyFire, by: i32, c: Who) -> bool {
    choice == FriendlyFire::Off && by == PARTY_TEAM && c.team == PARTY_TEAM && !c.ice_coffin
}
/// With On: is this character (not the caster) one that a spell area reaches?
pub fn in_reach(c: Who) -> bool {
    c.alive && matches!(c.kind, 5 | 7 | 9) && c.team != NEUTRAL_TEAM
}
/// The nearest `SLOTS` of the candidates (distance, handle), the nearest first; equal distances keep their order.
pub fn nearest(mut all: alloc::vec::Vec<(f32, i32)>) -> alloc::vec::Vec<i32> {
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    all.into_iter().take(SLOTS).map(|x| x.1).collect()
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::*;
    use crate::char_harm::layout::Character;
    use crate::features::{config, sys};
    use core::ffi::c_char;
    use core::ptr::addr_of;

    use crate::char_harm::ffi::{CF_DEAD, ST_ICE_COFFIN};

    /// The story's choice and when it was read. Read again once a second while something asks, so a change in the settings acts at once.
    static mut STORY: (FriendlyFire, u32, bool) = (FriendlyFire::Original, 0, false);

    unsafe fn story() -> FriendlyFire {
        let now = sys::GetTickCount();
        let (choice, at, known) = addr_of!(STORY).read();
        if known && now.wrapping_sub(at) < 1000 {
            return choice;
        }
        let mut buf = [0 as c_char; 32];
        config::ini_string(c"Game".as_ptr(), c"FriendlyFire".as_ptr(), c"Original".as_ptr(), buf.as_mut_ptr(), buf.len() as i32);
        let text = core::ffi::CStr::from_ptr(buf.as_ptr()).to_str().unwrap_or("");
        // anything else in the file is the game's own rule
        let choice = FriendlyFire::parse(text).unwrap_or_default();
        STORY = (choice, now, true);
        choice
    }

    /// The choice that holds now: the battle's while one runs, else the story's.
    pub unsafe fn choice() -> FriendlyFire {
        crate::skirmish::friendly_fire().unwrap_or_else(|| story())
    }

    unsafe fn who(c: *const Character) -> Who {
        Who {
            kind: (*c).type_,
            team: (*c).team,
            alive: (*c).flags & CF_DEAD == 0 && (*c).hp > 0.0,
            ice_coffin: crate::char_harm::status::rs_char_harm_has_status(c as *mut Character, ST_ICE_COFFIN),
        }
    }

    /// fx_frame's walls, axe spin and earthshaker: does what `by` does leave `c` alone?
    pub unsafe fn spares(c: *const u8, by: *const u8) -> bool {
        // the teams first: most calls end there
        let (c, by) = (c as *const Character, by as *const Character);
        !by.is_null() && (*by).team == PARTY_TEAM && (*c).team == PARTY_TEAM && is_spared(choice(), (*by).team, who(c))
    }

    /// get_hit_by_spell: does this spell leave `c` alone?
    pub unsafe fn spares_spell(c: *const u8, spell: i32, offensive: bool, source: i32) -> bool {
        // The four great dragons' spells (0x68-0x6b) are not marked offensive: they heal the party and hurt everyone else near.
        let harms = offensive || ((0x68..=0x6b).contains(&spell) && (*(c as *const Character)).type_ != 7);
        harms && spares(c, crate::objects::rs_living_from_handle(source) as *const u8)
    }

    /// fx_create_spell_area: with On, those the area reaches in place of the game's own list.
    pub unsafe fn area(caster: *const u8, candidates: impl Iterator<Item = (*const u8, f32, i32)>) -> Option<alloc::vec::Vec<i32>> {
        if choice() != FriendlyFire::On {
            return None;
        }
        Some(nearest(candidates.filter(|c| c.0 != caster && in_reach(who(c.0 as *const Character))).map(|c| (c.1, c.2)).collect()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;
    use FriendlyFire::*;

    const FRIEND: Who = Who { kind: 7, team: 0, alive: true, ice_coffin: false };

    #[test]
    fn names_read_back_and_nothing_else_does() {
        for c in CHOICES {
            assert_eq!(FriendlyFire::parse(c.name()), Some(c));
        }
        assert_eq!(FriendlyFire::parse(" off "), Some(Off));
        assert_eq!((FriendlyFire::parse(""), FriendlyFire::parse("1")), (None, None));
    }
    #[test]
    fn only_off_spares_and_only_the_partys_side() {
        let foe = Who { team: 3, kind: 5, ..FRIEND };
        assert!(is_spared(Off, 0, FRIEND) && is_spared(Off, 0, Who { kind: 5, ..FRIEND }));
        assert!(!is_spared(Off, 0, foe) && !is_spared(Off, 3, FRIEND) && !is_spared(Off, 3, foe));
        assert!(!is_spared(Original, 0, FRIEND) && !is_spared(On, 0, FRIEND));
        assert!(!is_spared(Off, 0, Who { ice_coffin: true, ..FRIEND }));
    }
    #[test]
    fn an_area_leaves_out_townspeople_neutrals_and_the_dead() {
        assert!(in_reach(FRIEND) && in_reach(Who { kind: 9, team: 3, ..FRIEND }));
        assert!(!in_reach(Who { kind: 4, ..FRIEND }) && !in_reach(Who { kind: 5, team: 1, ..FRIEND }) && !in_reach(Who { alive: false, ..FRIEND }));
    }
    #[test]
    fn the_nearest_six() {
        let all = vec![(4.0, 1), (1.0, 2), (3.0, 3), (9.0, 4), (2.0, 5), (2.0, 6), (0.5, 7), (8.0, 8)];
        assert_eq!(nearest(all), vec![7, 2, 5, 6, 3, 1]);
        assert_eq!(nearest(vec![(1.0, 9)]), vec![9]);
    }
}
