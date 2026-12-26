//! The battle mode, hero version (round 19, 2026-12-25, src/rust/notes/r19-skirmish.md): the player leads a hero and up to three companions, with
//! or without an army of friends, against an army, each fighter with the game's own AI. Not in the original.
//!
//! For the menu: `files::Folder::of_game()` lists, loads, saves and removes setups; `start` begins a battle from the main menu;
//! `take_setup_request` gives the setup whose battle ended with "Change setup". For the game: the functions below, each called from one line of
//! the game's code, and each doing nothing while no battle runs.
#![allow(static_mut_refs)]

#[path = "skirmish/setup.rs"]
pub mod setup;
#[path = "skirmish/files.rs"]
pub mod files;
#[cfg(not(test))]
#[path = "skirmish/battle.rs"]
pub mod battle;
#[cfg(not(test))]
#[path = "skirmish/trial.rs"]
mod trial;
#[path = "skirmish/result.rs"]
pub mod result;

#[cfg(not(test))]
pub use battle::{load_failed, party_dead, running, start, take_setup_request};
#[cfg(not(test))]
pub use hooks::*;

#[cfg(not(test))]
mod hooks {
    use super::battle::{self, battle, running, Ch, Phase};
    use alloc::format;
    use alloc::string::String;

    /// interface_frame: true when the result panel has taken the frame's input.
    #[inline(always)]
    pub unsafe fn takes_input(key: i32) -> bool {
        if !running() || !matches!(battle(), Some(b) if b.phase == Phase::Result) {
            return false;
        }
        super::result::frame(key);
        true
    }
    /// interface_draw, over the game's screens.
    #[inline(always)]
    pub unsafe fn draw() {
        if running() {
            if let Some(b) = battle() {
                super::result::draw(b);
            }
        }
    }
    /// add_hp, before the hit points change.
    #[inline(always)]
    pub unsafe fn hit(c: *mut u8, delta: f32, source: i32) {
        if running() {
            battle::hit(c as Ch, delta, source);
        }
    }
    /// The setup's choice while a battle runs (crate::friendly_fire asks).
    #[inline(always)]
    pub unsafe fn friendly_fire() -> Option<crate::friendly_fire::FriendlyFire> {
        if !running() {
            return None;
        }
        battle().as_ref().map(|b| b.setup.friendly_fire)
    }
    /// add_xp: nothing is learnt in a battle; only the setup's own level is given, before it begins.
    #[inline(always)]
    pub unsafe fn no_xp() -> bool {
        running() && !matches!(battle(), Some(b) if b.phase == Phase::Loading)
    }

    /// `skirmish ...`, the agent's commands for the tests: start SETUP | save NAME | status | party | list | end | again | menu | change.
    pub unsafe fn command(line: &str, out: &mut dyn FnMut(String)) {
        let (cmd, arg) = line.trim().split_once(' ').unwrap_or((line.trim(), ""));
        let folder = super::files::Folder::of_game();
        let in_result = matches!(battle(), Some(b) if b.phase == Phase::Result);
        match cmd {
            "start" => match folder.load(arg.trim()).and_then(|s| super::start(&s)) {
                Ok(()) => out(format!("skirmish start {arg}: on its way")),
                Err(e) => out(format!("skirmish start {arg}: refused: {e}")),
            },
            "save" => match folder.load(arg.trim()).and_then(|s| folder.save(arg.trim(), &s)) {
                Ok(()) => out(format!("skirmish save {arg}: done")),
                Err(e) => out(format!("skirmish save {arg}: {e}")),
            },
            "list" => {
                for e in folder.list() {
                    out(format!("skirmish setup {} \"{}\"{}{}", e.file, e.name, if e.built_in { ", built in" } else { "" }, e.fault.map_or(String::new(), |f| format!(": {f}"))));
                }
            }
            "status" => battle::status(out),
            "party" => battle::describe_party(out),
            "end" => out(format!("skirmish end: {}", if battle::give_up() { "given up" } else { "no battle to give up" })),
            "again" if in_result => battle::again(),
            "change" if in_result => battle::change_setup(),
            "menu" if in_result => battle::to_menu(),
            "again" | "change" | "menu" => out(format!("skirmish {cmd}: no result on the screen")),
            "play" | "cast" | "castby" | "strike" | "refill" | "slay" | "near" => super::trial::command(cmd, arg, out),
            _ => out("skirmish start SETUP | save NAME | list | status | party | end | again | change | menu | play 1/0 | cast SPELL [HANDLE/self] | castby HANDLE SPELL [HANDLE/self] | strike CASTER SPELL TARGET | refill | slay HANDLE | near [METRES]".into()),
        }
    }
}
