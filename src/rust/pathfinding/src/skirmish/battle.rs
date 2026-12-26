//! A battle from its start to its result, in the running game: the phases, the party, the two sides, who has won and what was done.
//! The fighters are the game's own creatures with the game's own AI. What is added is small: both sides know where the other one is
//! (`hunt`), nobody sleeps, and while a battle runs the game's story parts ask `running()` first (the hooks are listed in
//! src/rust/notes/r19-skirmish.md).
use super::result::{Outcome, Tally};
use super::setup::{cells, outfit_of, train, Group, Hero, Setup, FREE_SLOTS, FRONT, PARTY_AHEAD, RINGS, SPACING};
use crate::char_records::game as records;
use crate::char_records::layout::{ai_state, char_info, item_info, matrix, vector3, Character, ItemType, Player};
use crate::data::levels_hand::game_level_scripts::savegame;
use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};
use core::ffi::{c_char, c_int, CStr};
use core::ptr::{addr_of, addr_of_mut, null_mut};

pub type Ch = *mut Character;

#[allow(clashing_extern_declarations)]
extern "C" {
    static mut living_entity_pool: u8;
    static mut cur_character: *mut u8;
    static mut cur_summon: *mut u8;
    static mut game_flags: i32;
    static mut player_input: [u32; 3];
    static mut hud_target_mode: i32;
    static mut savegame_state: savegame;
    static mut party_list: Player;
    fn rs_ai_add_travel(s: *mut ai_state, p: *mut vector3, layer: i32, priority: i32, walk: bool) -> i32;
    fn rs_characterinfo_charinfo_find_by_name(name: *const c_char) -> c_int;
    fn rs_game_misc_gameseq_get_state() -> i32;
    fn rs_game_misc_gameseq_get_next_state() -> i32;
    fn rs_game_misc_gameseq_set_state(state: i32);
    fn rs_level_load_game_pause(a: i32, b: i32);
    fn rs_level_load_game_is_paused() -> bool;
    fn rs_gameplay_party_member_join(name: *const c_char, level: i32, leader: bool, place_at_start: bool, char_index: i32) -> *mut u8;
    fn rs_gameplay_camera_reset_to_player(snap: bool);
    fn rs_gameplay_combat_mode_set(on: bool);
    fn rs_visibility_states_game_change_level(filename: *const c_char, arg: *mut core::ffi::c_void);
    fn rs_skill_spell_spell_is_usable(spell: i32, c: Ch, ignore_cost: bool) -> bool;
    fn rs_item_types_reset_identified();
}

const CF_HIDDEN: u32 = 0x8;
const CF_DEAD: u32 = 0x80;
/// ai_state.flags: asleep until seen (ai_update_perception 0x472e80).
const AI_ASLEEP: u32 = 0x40;
const AI_IDLE: i32 = 1;
const TYPE_FRIEND: i32 = 4;
const TYPE_CREATURE: i32 = 5;
const TYPE_PARTY: i32 = 7;
const TYPE_BOSS: i32 = 9;
const GF_CUTSCENE: i32 = 0x20;
const GF_PARTY_DEAD: i32 = 0x40000;
const GF_MULTIPLAYER: i32 = 2;
const STATE_MENU: i32 = 1;
const STATE_NEW_GAME: i32 = 2;
const STATE_GAME: i32 = 4;
const POOL: usize = crate::characters::MAX_LIVING_ENTITIES;
/// The hero's side and the enemy's; the numbers are the game's own for the party and for a creature's foes (r19-battle.md).
const OURS: i32 = 0;
const THEIRS: i32 = 3;
/// How long the last blow is seen before the result covers it.
const ENDING: f32 = 2.5;
/// Every idle fighter looks for the nearest enemy this often. The fighters take turns, one part each frame.
const HUNT_EVERY: f32 = 0.5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    /// The level is on its way: nothing of the old one is touched any more.
    Loading,
    /// The party stands in the new level, the sides do not yet.
    Placing,
    Ready,
    Fighting,
    Ending,
    Result,
}

/// One creature of a side. The handle tells whether the pool record still holds it.
#[derive(Clone, Copy)]
struct Fighter {
    c: Ch,
    handle: i32,
    team: i32,
}

pub struct Battle {
    pub setup: Setup,
    pub phase: Phase,
    pub outcome: Outcome,
    fighters: Vec<Fighter>,
    clock: f32,
    seconds: f32,
    turn: f32,
    next: usize,
    hero_kills: u32,
    hero_damage: f32,
    /// What did not go as the setup says (tests read it: `skirmish status`).
    pub notes: Vec<String>,
}

static mut RUNNING: bool = false;
static mut BATTLE: Option<Battle> = None;
/// The setup the player wants to change, for the setup screen.
static mut REQUEST: Option<Setup> = None;

/// The switch the game's story parts ask. False in every story game.
#[inline(always)]
pub fn running() -> bool {
    unsafe { RUNNING }
}
pub unsafe fn battle() -> Option<&'static mut Battle> {
    if !RUNNING {
        return None;
    }
    (*addr_of_mut!(BATTLE)).as_mut()
}

fn zs(s: &str) -> Vec<u8> {
    crate::settings::ini::z(s.as_bytes())
}
unsafe fn text(p: *const i8) -> String {
    if p.is_null() { "?".into() } else { CStr::from_ptr(p as *const c_char).to_string_lossy().into_owned() }
}
pub unsafe fn name_of(c: Ch) -> String {
    text((*c).name.as_ptr())
}
unsafe fn message(s: &str) {
    crate::ui_core::rs_ui_core_hud_show_message(zs(s).as_ptr() as *const c_char);
}
unsafe fn hero_on_screen() -> Ch {
    addr_of!(cur_character).read() as Ch
}
unsafe fn pool_at(i: usize) -> Ch {
    (addr_of_mut!(living_entity_pool) as *mut Character).add(i)
}
/// Hidden ones count as alive: a summon's scene hides the field for a while.
pub unsafe fn alive(c: Ch) -> bool {
    (*c).flags & CF_DEAD == 0 && (*c).hp > 0.0
}
/// The game's living list, as a vector (what is done with it can change the list).
pub unsafe fn living() -> Vec<Ch> {
    extern "C" {
        static mut living_list: Character;
    }
    let end = addr_of_mut!(living_list);
    let mut v = Vec::new();
    let mut c = (*end).live_next;
    while !c.is_null() && c != end {
        v.push(c);
        c = (*c).live_next;
    }
    v
}
/// The party's members, dead ones too, without a summoned creature.
unsafe fn party() -> Vec<Ch> {
    let head = addr_of_mut!(party_list);
    let mut v = Vec::new();
    let mut p = (*head).next;
    while !p.is_null() && p != head {
        let c = crate::objects::rs_living_from_handle((*p).handle) as Ch;
        if !c.is_null() && c != addr_of!(cur_summon).read() as Ch {
            v.push(c);
        }
        p = (*p).next;
    }
    v
}
impl Fighter {
    unsafe fn alive(&self) -> bool {
        (*self.c).type_ != 0 && (*self.c).handle == self.handle && alive(self.c)
    }
}

// ---- Start and end ----------------------------------------------------------------------------------------------------------------------------

/// Starts a battle, from the main menu or out of a battle. The game goes to a new game in memory; no save is read or written.
pub unsafe fn start(setup: &Setup) -> Result<(), String> {
    setup.check()?;
    let state = rs_game_misc_gameseq_get_state();
    if game_flags & GF_MULTIPLAYER != 0 || !(state == STATE_MENU || state == STATE_GAME && RUNNING) {
        return Err("A battle starts from the main menu.".into());
    }
    let place = setup.place().ok_or("There is no such battlefield.")?;
    for g in setup.friends.iter().chain(&setup.enemies) {
        if rs_characterinfo_charinfo_find_by_name(zs(&g.kind).as_ptr() as _) < 0 {
            return Err(format!("This game does not have {}.", g.kind));
        }
    }
    let save = addr_of_mut!(savegame_state);
    crate::ls_core::rs_ls_core_set_pending_load(save.cast(), c"".as_ptr().cast(), -1);
    BATTLE = Some(Battle {
        setup: setup.clone(),
        phase: Phase::Loading,
        outcome: Outcome::GivenUp,
        fighters: Vec::new(),
        clock: 0.0,
        seconds: 0.0,
        turn: 0.0,
        next: 0,
        hero_kills: 0,
        hero_damage: 0.0,
        notes: Vec::new(),
    });
    if (*addr_of!(BEFORE)).is_empty() {
        BEFORE = core::slice::from_raw_parts(pool_at(0) as *const u8, crate::characters::POOL_BYTES).to_vec();
    }
    RUNNING = true;
    rs_visibility_states_game_change_level(zs(place.level).as_ptr() as _, null_mut());
    Ok(())
}

/// The game leaves a level: the battle is over unless this is the way to its own level.
pub unsafe fn level_left() {
    if RUNNING && !(matches!(battle(), Some(b) if b.phase == Phase::Loading) && rs_game_misc_gameseq_get_next_state() == STATE_NEW_GAME) {
        off();
    }
}
/// The free character records as they were before the first battle. A new character keeps some of what the last one in its record had (where it
/// wanted to go, its timers; the original does the same from level to level), and a battle uses many records, so a story game loaded after one
/// played differently.
static mut BEFORE: Vec<u8> = Vec::new();

/// The level is unloaded (after level_left).
pub unsafe fn level_unloaded() {
    let before = core::mem::take(&mut *addr_of_mut!(BEFORE));
    if RUNNING {
        BEFORE = before; // the next battle's level comes
        return;
    }
    let size = crate::characters::CHAR_SIZE;
    for (i, old) in before.chunks_exact(size).enumerate() {
        let was = old.as_ptr() as Ch;
        if (*pool_at(i)).type_ == 0 && core::ptr::read_unaligned(addr_of!((*was).type_)) == 0 {
            core::ptr::copy_nonoverlapping(old.as_ptr(), pool_at(i).cast(), size);
        }
    }
}
/// The battle's level could not be loaded.
pub unsafe fn load_failed() {
    if RUNNING {
        off();
        level_unloaded();
    }
}
unsafe fn off() {
    RUNNING = false;
    BATTLE = None;
    // The heroes' things were identified without a scroll.
    rs_item_types_reset_identified();
}

/// "Again": the same setup from the beginning.
pub unsafe fn again() {
    if let Some(s) = battle().map(|b| b.setup.clone()) {
        let _ = start(&s); // it was started once: the setup is sound
    }
}
pub unsafe fn to_menu() {
    rs_game_misc_gameseq_set_state(STATE_MENU);
}
/// "Change setup": keeps the setup for the setup screen and goes to the main menu, which can ask `take_setup_request`.
pub unsafe fn change_setup() {
    REQUEST = battle().map(|b| b.setup.clone());
    to_menu();
}
#[inline(always)]
pub unsafe fn has_setup_request() -> bool {
    (*addr_of!(REQUEST)).is_some()
}
pub unsafe fn take_setup_request() -> Option<Setup> {
    (*addr_of_mut!(REQUEST)).take()
}

/// The player's "quit to the main menu": the battle's result first. False when the game shall go on with it.
pub unsafe fn give_up() -> bool {
    match battle() {
        Some(b) if matches!(b.phase, Phase::Ready | Phase::Fighting) => {
            b.outcome = Outcome::GivenUp;
            if game_flags & GF_CUTSCENE != 0 {
                // A dragon's scene hides the world and the interface; `frame` shows the result when it is over.
                (b.phase, b.clock) = (Phase::Ending, 0.0);
            } else {
                show_result(b);
            }
            true
        }
        _ => false,
    }
}

/// A screen of the game that has no sense in a battle: true when something stands in its place.
pub unsafe fn instead_of_screen(id: i32) -> bool {
    const MAP: i32 = 3;
    const SAVE_OR_LOAD: i32 = 8;
    const GAME_MENU: i32 = 9;
    let Some(b) = battle() else { return false };
    match id {
        GAME_MENU if matches!(b.phase, Phase::Ready | Phase::Fighting | Phase::Ending) => {
            let (t, s) = (tally(b), b.seconds as i32);
            let ours = (t.party.0 + t.friends.0, t.party.1 + t.friends.1);
            super::pause_menu::open(format!("The battle stands still at {}:{:02}. Your side has lost {} of {}, the enemy {} of {}.", s / 60, s % 60, ours.1, ours.0, t.enemies.1, t.enemies.0));
            true
        }
        GAME_MENU => true,
        MAP => {
            message("There is no map of a battlefield.");
            true
        }
        SAVE_OR_LOAD => {
            message("There is no saving and loading in a battle.");
            true
        }
        _ => false,
    }
}
/// The quick load key: a battle is not lost by a slip of the finger.
pub unsafe fn no_quick_load() -> bool {
    if RUNNING {
        message("There is no saving and loading in a battle.");
    }
    RUNNING
}

/// Nobody of the party is alive (party_check_all_dead, before the Game Over screen).
pub unsafe fn party_dead() {
    if let Some(b) = battle() {
        if matches!(b.phase, Phase::Ready | Phase::Fighting) {
            finish(b, Outcome::Defeat);
        }
    }
}

unsafe fn finish(b: &mut Battle, outcome: Outcome) {
    b.outcome = outcome;
    b.phase = Phase::Ending;
    b.clock = ENDING;
    message(if outcome == Outcome::Victory { "Victory!" } else { "Your party has fallen." });
}

unsafe fn show_result(b: &mut Battle) {
    b.phase = Phase::Result;
    crate::ui_core::rs_ui_core_clear_frame_flag_5bd504(); // an open question box
    if crate::ui_core::rs_ui_core_interface_get_screen() != 0 {
        crate::ui_core::rs_ui_core_interface_set_screen(0, null_mut());
    }
    addr_of_mut!(hud_target_mode).write(-1);
    // No click reaches the field any more: the mouse is not read with this flag set, and what it said last is taken back.
    game_flags |= GF_PARTY_DEAD;
    addr_of_mut!(player_input).write([0; 3]);
    if !rs_level_load_game_is_paused() {
        rs_level_load_game_pause(0, 0);
    }
    super::result::open();
}

// ---- The party ----------------------------------------------------------------------------------------------------------------------------------

/// level_spawn_party in a battle: the setup's party instead of the new game's Joseph. The level loads the models of what they wear afterwards.
pub unsafe fn spawn_party() {
    let Some(b) = battle() else { return };
    let level = b.setup.hero_level;
    let mut heroes = vec![b.setup.hero];
    heroes.extend(&b.setup.companions);
    for (i, &h) in heroes.iter().enumerate() {
        let c = rs_gameplay_party_member_join(zs(h.name()).as_ptr() as _, level, i == 0, false, -1) as Ch;
        if c.is_null() {
            b.notes.push(format!("{} did not come", h.name()));
            continue;
        }
        let p = crate::player::rs_player_from_handle((*c).handle) as *mut Player;
        let table = (*p).progression as *const crate::char_records::shims::skill_progression;
        let known: Vec<(u8, i32)> = (0..(*p).num_progression as usize).map(|i| ((*table.add(i)).skill as u8, (*table.add(i)).level)).collect();
        for (skill, value) in train(h, level, &known) {
            (*c).skill[skill as usize] = value;
        }
        (*p).skill_points = 0;
        for item in outfit_of(h, level).items {
            wear(b, c, item, -1);
        }
        if h == Hero::Joseph {
            rings(b, c, level);
        }
        // no "+Level!" over the heads
        crate::char_records::game::rs_char_records_set_floating_text(c.cast(), c"".as_ptr().cast(), 0.0, 0, 0, 0);
    }
    // the potions of a new game, more of them for a longer way
    let tonics = |name: &str, n: i32| crate::party_inventory::rs_party_inventory_add_by_name(zs(name).as_ptr() as _, n, -1, 1);
    tonics("Health Tonic", 5);
    if level >= 10 {
        tonics("Healing Elixir", 5);
    }
    b.phase = Phase::Placing;
}

unsafe fn identified(item: *mut item_info) {
    (*(*item).type_).flags &= !1; // ITF_NOT_IDENTIFIED; `off` puts it back
}
/// Puts an item on. `slot` counts for a ring (1 or 2): the game asks for it.
unsafe fn wear(b: &mut Battle, c: Ch, name: &str, slot: i32) {
    let item = crate::items::rs_item_create_by_name(zs(name).as_ptr() as _) as *mut item_info;
    if item.is_null() {
        return b.notes.push(format!("no item {name}"));
    }
    identified(item);
    let t = (*item).type_ as *mut ItemType;
    if !crate::items::rs_character_meets_item_requirements(c.cast(), t.cast()) {
        b.notes.push(format!("{} should not wear {name}", text((*c).name.as_ptr())));
    }
    // The place among the nine for each kind of item (item_types' slot: neck, finger, hands, feet, weapon, shield, torso, legs, heavy, two-handed).
    const PLACE: [i32; 10] = [0, 1, 3, 4, 5, 6, 7, 8, 7, 5];
    let kind = (t as *const u8).add(0x2c).cast::<i32>().read();
    let Some(&place) = usize::try_from(kind).ok().and_then(|k| PLACE.get(k)) else { return b.notes.push(format!("{name} cannot be worn")) };
    let slot = if slot > 0 { slot } else if place == 1 && !(*c).equipment[1].is_null() { 2 } else { place };
    let (mut old1, mut old2) = (null_mut(), null_mut());
    crate::party_inventory::rs_character_equip_item(&mut old1, &mut old2, c.cast(), slot, item.cast());
    for old in [old1, old2] {
        if !old.is_null() {
            crate::party_inventory::rs_party_inventory_add_item(old, 1, 1);
        }
    }
}

/// Joseph's rings and what the story's summons ask for: the flags of the acts and the rings' own experience.
unsafe fn rings(b: &mut Battle, c: Ch, level: i32) {
    let own: Vec<_> = RINGS.iter().filter(|r| level >= r.2).collect();
    if own.is_empty() {
        return;
    }
    let save = addr_of_mut!(savegame_state);
    let flag = |l: i32, name: &CStr| crate::ls_core::rs_ls_core_set_flag(save.cast(), l, name.as_ptr().cast(), true);
    flag(0x18, c"got_ring_of_darkness");
    flag(0x18, c"lpalaceint_ring_tutorial_part1"); // the page that explains the ring
    for (i, r) in own.iter().enumerate() {
        crate::ls_core::rs_ls_core_set_int(save.cast(), 4, zs(r.1).as_ptr(), (*c).xp.min(60000));
        if i + 2 >= own.len() {
            wear(b, c, r.0, 1 + (i + 2 - own.len()) as i32);
        } else {
            crate::party_inventory::rs_party_inventory_add_by_name(zs(r.0).as_ptr() as _, 1, -1, 1);
        }
    }
    if own.iter().any(|r| r.0 == "Ring of Water") {
        flag(0x10, c"got_ring_of_water");
    }
    if own.iter().any(|r| r.0 == "Ring of Forest") {
        flag(0x14, c"got_ring_of_forest");
    }
}

/// The six quick buttons under a portrait: what the hero can do, the most useful first. (true: a skill, false: a spell)
const BUTTONS: [&[(bool, i32)]; 4] = [
    // summon; fireball, meteor storm, wrath of god, heal, protect, fire arrow
    &[(true, 0x1b), (false, 26), (false, 28), (false, 20), (false, 0), (false, 21), (false, 25)],
    // double attack, push, kick; heal
    &[(true, 0xd), (true, 0xe), (true, 0xf), (false, 0)],
    // backstab, aimed attack, kick, trip; blind, silence
    &[(true, 0x12), (true, 0x11), (true, 0xf), (true, 0x10), (false, 7), (false, 8)],
    // heal, regenerate, cure, lightning, freeze, blizzard, fireball, icicle
    &[(false, 0), (false, 2), (false, 15), (false, 35), (false, 34), (false, 26), (false, 32)],
];
unsafe fn quick_buttons(c: Ch) {
    let species = (*(*c).info).species;
    let Some(list) = usize::try_from(species).ok().and_then(|s| BUTTONS.get(s)) else { return };
    let ring = !(*c).equipment[1].is_null();
    let can = |&&(skill, id): &&(bool, i32)| match skill {
        true => (*c).skill[id as usize] > 0 && (id != 0x1b || ring),
        false => rs_skill_spell_spell_is_usable(id, c, true),
    };
    for (slot, &(skill, id)) in list.iter().filter(can).take(6).enumerate() {
        crate::ls_core::rs_ls_core_hot_button_set(addr_of_mut!(savegame_state).cast(), skill as i32, id, species, slot as i32);
    }
}

// ---- The field ----------------------------------------------------------------------------------------------------------------------------------

/// Looks for the ground under a character. The game looks 10 m up and down from the place it is given; the way to the ground can be longer.
unsafe fn to_ground(c: Ch, y: f32) -> bool {
    for dy in [0.0, -18.0, 18.0, -36.0, 36.0] {
        (*c).pos.y = y + dy;
        crate::char_motion::rs_char_motion_find_ground(c.cast());
        (*c).last_pos = (*c).pos;
        if (*c).ground_face != -1 {
            return true;
        }
    }
    (*c).pos.y = y;
    false
}
fn looking(fx: f32, fz: f32) -> matrix {
    matrix {
        rvec: vector3 { x: fz, y: 0.0, z: -fx },
        uvec: vector3 { x: 0.0, y: 1.0, z: 0.0 },
        fvec: vector3 { x: fx, y: 0.0, z: fz },
    }
}

/// The first frame in the level: the level's own creatures go, the sides come.
unsafe fn place_sides(b: &mut Battle) {
    for c in living() {
        if matches!((*c).type_, TYPE_FRIEND | TYPE_CREATURE | TYPE_BOSS) {
            records::rs_char_records_deinit(c);
        }
    }
    let (Some(place), false) = (b.setup.place(), hero_on_screen().is_null()) else {
        b.notes.push("no hero, no fight".into());
        return to_menu();
    };
    let y = (*hero_on_screen()).pos.y;
    // the party in a row in front of its side
    for (i, c) in party().into_iter().enumerate() {
        let side = [0.0, 1.5, -1.5, 3.0][i.min(3)];
        let back = FRONT - PARTY_AHEAD;
        (*c).pos = vector3 { x: place.x - place.dx * back + place.dz * side, y, z: place.z - place.dz * back - place.dx * side };
        (*c).orient = looking(place.dx, place.dz);
        if !to_ground(c, y) {
            b.notes.push(format!("no ground under {}", text((*c).name.as_ptr())));
        }
        (*c).hp = crate::char_harm::stats::rs_char_harm_get_max_stat(c.cast(), 0) as f32;
        (*c).ap = crate::char_harm::stats::rs_char_harm_get_max_stat(c.cast(), 1) as i16;
        quick_buttons(c);
    }
    let y = (*hero_on_screen()).pos.y;
    let (friends, enemies) = (b.setup.friends.clone(), b.setup.enemies.clone());
    place_side(b, &friends, OURS, (place.x, place.z), (place.dx, place.dz), y);
    place_side(b, &enemies, THEIRS, (place.x, place.z), (-place.dx, -place.dz), y);
    let free = (0..POOL).filter(|&i| (*pool_at(i)).type_ == 0).count();
    if free < FREE_SLOTS {
        b.notes.push(format!("only {free} character slots free"));
    }
    masks(b, false);
    rs_gameplay_camera_reset_to_player(true);
    rs_gameplay_combat_mode_set(true);
    b.phase = Phase::Ready;
    b.clock = b.setup.ready;
    message("Get ready...");
}

/// What a fighter holds and wears gets its model. The level's load does this for the creatures it has itself (rs_items_level_load); a fighter comes
/// after that, and without a model an archer never lets an arrow go (combat_fire_weapon_missile looks for the arrow's place in it).
unsafe fn arm(b: &mut Battle, c: Ch) {
    const FOR_THE_LEVEL: i32 = 17;
    for e in (*c).equipment.iter().filter(|e| !e.is_null()) {
        let t = (**e).type_;
        if crate::shops::rs_shops_item_page_in(crate::items::index_of_type(t.cast()), FOR_THE_LEVEL, 0) == 0 {
            b.notes.push(format!("no model for {}", text((*t).name)));
        }
    }
}

/// One side's groups behind each other, the first in front, looking to (`fx`, `fz`), their first row `FRONT` from the middle.
unsafe fn place_side(b: &mut Battle, groups: &[Group], team: i32, mid: (f32, f32), (fx, fz): (f32, f32), y: f32) {
    let mut depth = FRONT;
    let layer = (*hero_on_screen()).layer;
    let orient = looking(fx, fz);
    for g in groups {
        let ci = rs_characterinfo_charinfo_find_by_name(zs(&g.kind).as_ptr() as _);
        let info = (addr_of_mut!(crate::characterinfo::char_infos) as *mut char_info).add(ci as usize);
        let size = (*info).size;
        let spacing = SPACING * (size as f32).clamp(1.0, 3.0);
        let mut here = 0;
        let mut last = 0.0f32;
        for (side, back) in cells(spacing) {
            if here == g.count {
                break;
            }
            let away = depth + back;
            let pos = vector3 { x: mid.0 - fx * away + fz * side, y, z: mid.1 - fz * away - fx * side };
            if !crate::pfgeom::rs_pf_point_is_navigable(addr_of!(pos).cast(), size, layer) {
                continue;
            }
            let c = crate::characters::rs_living_entity_create(TYPE_CREATURE, ci, addr_of!(pos).cast(), addr_of!(orient).cast(), true, layer, g.level, 0,
                                                               false) as Ch;
            if c.is_null() {
                break;
            }
            if (*c).ground_face == -1 && !to_ground(c, y) {
                records::rs_char_records_deinit(c); // a place without ground is no place
                continue;
            }
            crate::char_motion::rs_char_motion_set_ai_active(c.cast(), 1);
            if here == 0 {
                arm(b, c); // the others of the group hold the same
            }
            b.fighters.push(Fighter { c, handle: (*c).handle, team });
            here += 1;
            last = back;
        }
        if here < g.count {
            b.notes.push(format!("room for {here} of {} {}", g.count, g.kind));
        }
        depth += last + spacing;
    }
}

/// Lets the two sides at each other, or keeps them apart.
unsafe fn masks(b: &Battle, fight: bool) {
    let mask = |foe: i32| if fight { 1u32 << foe } else { 0 };
    for f in b.fighters.iter().filter(|f| f.alive()) {
        records::rs_char_records_set_team_mask(f.c, f.team, mask(if f.team == OURS { THEIRS } else { OURS }));
    }
    for c in living() {
        if (*c).type_ == TYPE_PARTY {
            records::rs_char_records_set_team_mask(c, OURS, mask(THEIRS));
        }
    }
}

// ---- Every frame --------------------------------------------------------------------------------------------------------------------------------

/// state_game_frame, before the game looks whether the party is dead. `dt`: the frame's game time.
pub unsafe fn frame(dt: f32) {
    let Some(b) = battle() else { return };
    match b.phase {
        Phase::Loading | Phase::Result => return,
        Phase::Placing => return place_sides(b),
        _ => {}
    }
    if rs_level_load_game_is_paused() || game_flags & GF_CUTSCENE != 0 {
        return;
    }
    for f in b.fighters.iter().filter(|f| f.alive()) {
        (*f.c).ai.flags &= !AI_ASLEEP;
    }
    match b.phase {
        Phase::Ready => {
            b.clock -= dt;
            if b.clock <= 0.0 {
                b.phase = Phase::Fighting;
                masks(b, true);
                message("Fight!");
            }
        }
        Phase::Fighting => {
            b.seconds += dt;
            hunt(b, dt);
            super::trial::frame(dt);
            // by the living list too: a summon whose master dies turns against his friends
            if !b.fighters.iter().any(|f| f.team == THEIRS && f.alive()) && !living().into_iter().any(|c| (*c).team == THEIRS && alive(c)) {
                finish(b, Outcome::Victory);
            }
        }
        _ => {
            b.clock -= dt;
            if b.clock <= 0.0 {
                show_result(b);
            }
        }
    }
}

/// An idle fighter without a target walks to the nearest living enemy, wherever that is; the game's own look-out takes over on the way. The
/// party is left alone: it follows its leader.
unsafe fn hunt(b: &mut Battle, dt: f32) {
    let n = b.fighters.len();
    if n == 0 {
        return;
    }
    b.turn += n as f32 * dt / HUNT_EVERY;
    let turns = (b.turn as usize).min(n);
    b.turn = if turns == n { 0.0 } else { b.turn - turns as f32 };
    if turns == 0 {
        return;
    }
    let all = living();
    for _ in 0..turns {
        b.next = (b.next + 1) % n;
        let f = b.fighters[b.next];
        if !f.alive() || (*f.c).ai.mode != AI_IDLE || (*f.c).ai.target != -1 {
            continue;
        }
        let c = f.c;
        let dist = |o: Ch| {
            let (x, z) = ((*o).pos.x - (*c).pos.x, (*o).pos.z - (*c).pos.z);
            x * x + z * z
        };
        let near = all.iter().copied().filter(|&o| o != c && (*o).flags & CF_HIDDEN == 0 && alive(o) && records::rs_char_records_is_enemy(c, o))
            .min_by(|&p, &q| dist(p).total_cmp(&dist(q)));
        if let Some(o) = near {
            let mut p = (*o).pos;
            rs_ai_add_travel(addr_of_mut!((*c).ai), &mut p, (*o).layer, 1, false);
        }
    }
}

// ---- What the game's other parts ask ---------------------------------------------------------------------------------------------------------------

/// add_hp, just before the hit points change: what the hero did. A creature Joseph has summoned counts as his own hand.
pub unsafe fn hit(c: Ch, delta: f32, source: i32) {
    let Some(b) = battle() else { return };
    if !(delta < 0.0) || (*c).team == OURS || b.phase != Phase::Fighting {
        return;
    }
    let by = crate::objects::rs_living_from_handle(source) as Ch;
    if by.is_null() || (*by).info.is_null() {
        return;
    }
    let hero = b.setup.hero;
    let summoned = by == addr_of!(cur_summon).read() as Ch && hero == Hero::Joseph;
    if !summoned && !((*by).type_ == TYPE_PARTY && (*(*by).info).species == hero as i32) {
        return;
    }
    let before = (*c).hp.max(0.0);
    b.hero_damage += before.min(-delta);
    if before > 0.0 && before + delta <= 0.0 {
        b.hero_kills += 1;
    }
}

pub unsafe fn tally(b: &Battle) -> Tally {
    let side = |team: i32| {
        let all = b.fighters.iter().filter(|f| f.team == team);
        (all.clone().count(), all.filter(|f| !f.alive()).count())
    };
    let p = party();
    Tally {
        seconds: b.seconds,
        friends: side(OURS),
        enemies: side(THEIRS),
        party: (p.len(), p.iter().filter(|&&c| !alive(c)).count()),
        hero_kills: b.hero_kills,
        hero_damage: b.hero_damage,
    }
}

/// The state of the battle in one line, and what did not go to plan (agent command `skirmish status`).
pub unsafe fn status(out: &mut dyn FnMut(String)) {
    let Some(b) = battle() else {
        let used = (0..POOL).filter(|&i| (*pool_at(i)).type_ != 0).count();
        return out(format!("skirmish: none, {used} character slots used, setup wanted: {}", (*addr_of!(REQUEST)).as_ref().map_or("-", |s| s.name.as_str())));
    };
    let t = tally(b);
    let used = (0..POOL).filter(|&i| (*pool_at(i)).type_ != 0).count();
    out(format!("skirmish: {:?} \"{}\" {:?} {:.1} s, party {} lost {}, friends {} lost {}, enemies {} lost {}, hero kills {} damage {:.0}, {used} slots", b.phase, b.setup.name,
                b.outcome, t.seconds, t.party.0, t.party.1, t.friends.0, t.friends.1, t.enemies.0, t.enemies.1, t.hero_kills, t.hero_damage));
    for n in &b.notes {
        out(format!("skirmish note: {n}"));
    }
}

/// The party in detail: hit points, skills, clothes (agent command `skirmish party`).
pub unsafe fn describe_party(out: &mut dyn FnMut(String)) {
    for c in party() {
        let r = &*c;
        let worn: Vec<String> = r.equipment.iter().filter(|e| !e.is_null()).map(|&e| text((*(*e).type_).name)).collect();
        let skills: Vec<String> = r.skill.iter().enumerate().filter(|s| *s.1 > 0).map(|(i, v)| format!("{i}:{v}")).collect();
        out(format!("{} level {} xp {} hp {:.0}/{} ap {}/{} team {} mask {:x} wears {} skills {}", text(r.name.as_ptr()), r.level, r.xp, r.hp,
                    crate::char_harm::stats::rs_char_harm_get_max_stat(c.cast(), 0), r.ap, crate::char_harm::stats::rs_char_harm_get_max_stat(c.cast(), 1),
                    r.team, r.enemy_team_mask, worn.join(", "), skills.join(" ")));
    }
}
