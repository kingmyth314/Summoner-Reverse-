//! Round 20 (2026-12-26, notes/r20-editor.md): undo and redo of the script editor, and its questions before unsaved changes go. Not in the original.
//! `[Editor] Extras=0`: none of it, the editor is as before.
//!
//! Every edit is made inside one of two calls: the editor's windows get a key or a click (input_os.rs), and the editor's frame looks at the mouse
//! (editor_world.rs); the console's `remove_nav` is the third. Each is wrapped in `event`: what a Save can write is read before and after it
//! (`read_doc`), and the difference is a step of the history (editor_history.rs). `apply` puts a difference back: only what the step changed is
//! written, so that everything the running level did meanwhile stays.
#![cfg(not(test))]
#![allow(static_mut_refs, clashing_extern_declarations, clippy::missing_safety_doc)]

use crate::editor_history::{self as eh, align, diff, Action, Ambient, Change, CharChange, Chara, Click, Delta, Doc, Door, Entry, History, Id, Item, Nav, Place, Script};
use crate::editor_keep::keep;
use crate::editor_shared as es;
use crate::editor_values::values;
use crate::editor_world as ew;
use crate::ls_common::defs as ls;
use alloc::{format, string::String, vec::Vec};
use core::ffi::{c_char, c_void, CStr};
use core::ptr::{addr_of, addr_of_mut, null_mut};
use alloc::ffi::CString;

type P = *mut u8;

extern "C" {
    static mut script_editor_hover: ew::Pick;
    static mut script_editor_sel: ew::Pick;
    static mut script_editor_ui_created: bool;
    static mut script_editor_cur_script: P;
    static mut script_editor_cur_action: P;
    static mut script_editor_name_inputbox: u8;
    static mut script_editor_new_button: u8;
    static mut script_editor_change_button: u8;
    static mut script_editor_lists_dirty: bool;
    static mut script_editor_load_window: u8;
    static mut script_ambients_dirty: bool;
    static mut script_level_items_dirty: bool;
    static script_action_names: [*const c_char; 33];
    static mut font_small: i32;
    static mut game_flags: i32;
    static mut game_camera: u8;
    static mut cur_character: P;
    static mut living_list: u8;
    static mut living_list_inactive: u8;
    static mut navpoint_count: i32;
    static mut navpoints: u8;
    static mut cutscene_navpoint_count: i32;
    static mut cutscene_navpoints: u8;
    static mut script_object_count: i32;
    static mut script_objects: u8;
    static mut cutscene_script_object_count: i32;
    static mut cutscene_script_objects: u8;
    static mut lc_entry_count: i32;
    static mut lc_entries: u8;
    static mut level_item_count: i32;
    static mut level_items: u8;
    static mut level_ambient_count: i32;
    static mut level_ambients: u8;
    static mut sounds: u8;
    static mut level_s3d: u8;
    static mut level_info: u8;
    static mut char_infos: u8;
    static mut savegame_state: u8;
    static mut obj_active_list: u8;
    static mut party_list: u8;
    static mut player_list_other: u8;

    fn _stricmp(a: *const c_char, b: *const c_char) -> i32;
    #[link_name = "rs_input_os_mouse_is_down"] fn mouse_is_down(b: i32) -> bool;
    #[link_name = "rs_input_os_mouse_was_pressed"] fn mouse_was_pressed(b: i32) -> bool;
    #[link_name = "rs_living_from_handle"] fn living_from_handle(h: i32) -> P;
    #[link_name = "rs_obj_from_handle"] fn obj_from_handle(h: i32) -> P;
    #[link_name = "rs_ls_common_level_ambient_remove"] fn level_ambient_remove(i: i32);
    #[link_name = "rs_ls_common_level_ambient_add"] fn level_ambient_add(snd: i32, pos: *mut c_void, delay: i32);
    #[link_name = "_Z14snd_get_handlePKcfffib"]
    fn snd_get_handle(name: *const c_char, min_range: f32, volume: f32, rolloff: f32, group: i32, from_start: bool) -> i32;
    #[link_name = "_Z29sound_emitter_update_positioniPK7vector3S1_f"]
    fn sound_emitter_update_position(e: i32, pos: *const f32, vel: *const f32, f: f32);
    #[link_name = "rs_ls_core_two_stage_get"] fn two_stage_get(this: *mut c_void, open: *mut bool, locked: *mut bool, obj: *mut c_void);
    #[link_name = "rs_ls_core_two_stage_set"] fn two_stage_set(this: *mut c_void, open: bool, locked: bool, obj: *mut c_void);
    #[link_name = "rs_ls_core_level_item_add"] fn savegame_item_add(this: P, name: *const c_char) -> i32;
    #[link_name = "rs_ls_core_level_item_remove"] fn savegame_item_remove(this: *mut c_void, name: *const c_char) -> i32;
    #[link_name = "rs_ls_core_level_item_has"] fn savegame_item_has(this: P, name: *const c_char) -> i32;
    #[link_name = "rs_ctor_ui_window"] fn ui_window_ctor(w: P);
    #[link_name = "rs_ctor_ui_static"] fn ui_static_ctor(s: P);
    #[link_name = "rs_ctor_ui_button"] fn ui_button_ctor(b: P);
    #[link_name = "rs_ui_window_init"] fn ui_window_init(this: P, x: i32, y: i32, w: i32, h: i32, id: i32, flags: i32);
    #[link_name = "rs_ui_gadget_button_create"] fn ui_button_create(this: P, window: P, x: i32, y: i32, w: i32, h: i32, id: i32, flags: i32, owned: bool);
    #[link_name = "rs_ui_gadget_button_set_text"] fn ui_button_set_text(this: P, text: *const c_char);
    #[link_name = "rs_ui_gadget_static_create"] fn ui_static_create(this: P, window: P, x: i32, y: i32, w: i32, h: i32, id: i32, owned: bool);
    #[link_name = "rs_ui_gadget_static_set_text"] fn ui_static_set_text(this: P, text: *const c_char);
    #[link_name = "rs_ui_gadget_set_hotkey"] fn ui_gadget_set_hotkey(this: *mut c_void, key: i32, slot: i32);
}

macro_rules! g {
    ($s:ident) => { addr_of_mut!($s) as P };
}
unsafe fn rd<T: Copy>(p: P, off: usize) -> T {
    (p.wrapping_add(off) as *const T).read_unaligned()
}
unsafe fn wr<T>(p: P, off: usize, v: T) {
    (p.wrapping_add(off) as *mut T).write_unaligned(v)
}
unsafe fn text(p: *const c_char) -> Vec<u8> {
    if p.is_null() { Vec::new() } else { CStr::from_ptr(p).to_bytes().to_vec() }
}
unsafe fn text_at(p: P, off: usize) -> Vec<u8> {
    text(p.wrapping_add(off) as *const c_char)
}
/// A text into a field that held it before.
unsafe fn put_text(d: P, off: usize, s: &[u8]) {
    core::ptr::copy_nonoverlapping(s.as_ptr(), d.wrapping_add(off), s.len());
    *d.wrapping_add(off + s.len()) = 0;
}
fn c(s: &str) -> CString {
    CString::new(s.replace('\0', "")).unwrap_or_default()
}

// The layouts not in editor_world's or the level scripts' lists (x64; editor_windows.rs and editor_files.rs have the same numbers).
const CH_LEVEL: usize = 0x664;
const CH_XP: usize = 0x668;
const CH_HANDLE: usize = 0x90;
const CH_INACTIVE: u32 = 0x20;
const CH_SUMMONED: u32 = 0x100;
/// +Miniboss, +Level: (the flags a Save writes).
const CH_FLAGS_KEPT: u32 = 0x40_0040;
const SA_TEXT: usize = 0x10;
const SA_ARG0C: usize = 0x14;
const SA_ARG10: usize = 0x18;
const SA_FLAG14: usize = 0x1c;
const DI_STATE: usize = 0x54;
const DI_LOCK: usize = 0x58;
const DI_KEY: usize = 0x5c;
const DI_SOUNDS: [usize; 2] = [0x60, 0x70];
const SR_HANDLE: usize = 8;
const SR_PARAMS: usize = 12;
const LOBJ_SIZE: usize = 0x90;
const S3D_NUM_MESHES: usize = 0x38;
const S3D_MESHES: usize = 0x40;
const LC_NAME: usize = 8;
const LC_FLAGS: usize = 0x108;
const LC_GOLD: usize = 0x10c;
const LI_TYPE: usize = 0x40;
const LI_COUNT: usize = 0x48;
const LI_FLAG_LEVEL: usize = 0x58;
const LI_FLAG: usize = 0x5c;
const SND_NUMBERS: [usize; 3] = [0x2c, 0x28, 0x34]; // min range, volume, roll-off
const OBJ_NEXT: usize = 8;
const OBJ_TYPE: usize = 0x18;
const IO_LEVEL_ITEM: usize = 180;
const UI_CALLBACK: usize = 0x260;
const UI_FONT_STATIC: usize = 0x3c0;
const UI_FONT_BUTTON: usize = 0x3c8;
const KEY_UNDO: i32 = 0x4000 | 0x2c;
const KEY_REDO: i32 = 0x4000 | 0x15;

// ---- The state ----

struct State {
    on: Option<bool>,
    history: History,
    /// The id of each navpoint record, of the level script and of the cutscene script; of each character by its handle.
    navs: [Vec<Id>; 2],
    chars: Vec<(Id, i32)>,
    last_id: Id,
    /// Counts the times the script was read anew or a cutscene script came or went: a difference across one is no step.
    epoch: u32,
    /// The cutscene script changed since the last action.
    cutscene_new: bool,
    inside: bool,
    saved_inside: bool,
    mouse_down: bool,
    request: Option<bool>,
    /// A question was answered with Yes: the call it held back goes through.
    confirmed: bool,
    asking: bool,
    /// Changes that were not saved when their level was left.
    lost: Option<Vec<u8>>,
    level: Vec<u8>,
    tables: [Table; 2],
    undone: bool,
    /// For the tests: steps whose result did not read back as wanted, and tables that somebody else changed.
    wrong: u32,
}
/// A level table or level_items.tbl on the disk, for a Save after an undo: rewritten from the text before this level's first Save, so that a
/// line taken out and put back stands where it stood.
#[derive(Default)]
struct Table {
    first: Vec<u8>,
    last: Vec<u8>,
    read: Vec<u8>,
    known: bool,
}
const NO_TABLE: Table = Table { first: Vec::new(), last: Vec::new(), read: Vec::new(), known: false };
static mut STATE: State = State {
    on: None, history: History::new(), navs: [Vec::new(), Vec::new()], chars: Vec::new(), last_id: 0, epoch: 0, cutscene_new: false, inside: false, saved_inside: false,
    mouse_down: false, request: None, confirmed: false, asking: false, lost: None, level: Vec::new(), tables: [NO_TABLE, NO_TABLE], undone: false, wrong: 0,
};
/// The cutscene script's navpoints have ids of their own kind (editor_history.rs).
fn fresh_nav(last: &mut Id, k: usize) -> Id {
    fresh(last) | if k == 1 { eh::OF_CUTSCENE } else { 0 }
}
/// Main thread only.
unsafe fn st() -> &'static mut State {
    &mut *addr_of_mut!(STATE)
}
/// [Editor] Extras: read once.
pub unsafe fn on() -> bool {
    *st().on.get_or_insert_with(|| crate::host_keys::editor_extras())
}
fn fresh(last: &mut Id) -> Id {
    *last += 1;
    *last
}

// ---- Reading ----

unsafe fn nav_table(k: usize) -> (P, i32) {
    if k == 0 { (g!(navpoints), navpoint_count) } else { (g!(cutscene_navpoints), cutscene_navpoint_count) }
}
unsafe fn nav_at(k: usize, i: usize) -> P {
    nav_table(k).0.wrapping_add(i * ew::NP_SIZEOF)
}
unsafe fn read_nav(np: P, id: Id) -> Nav {
    Nav { id, name: text_at(np, ew::NP_NAME), heading: rd(np, ew::NP_HEADING), pos: rd(np, ew::NP_POS), layer: rd(np, ew::NP_LAYER),
        ground: rd(np, ew::NP_GROUND), ty: rd(np, ew::NP_TYPE) }
}
/// Table and number of the record at an address.
unsafe fn nav_place(np: P) -> Option<(usize, usize)> {
    (0..2).find_map(|k| {
        let (base, n) = nav_table(k);
        let off = (np as usize).checked_sub(base as usize)?;
        (off % ew::NP_SIZEOF == 0 && off / ew::NP_SIZEOF < n.max(0) as usize).then_some((k, off / ew::NP_SIZEOF))
    })
}
unsafe fn nav_id(np: P) -> Id {
    nav_place(np).and_then(|(k, i)| st().navs[k].get(i).copied()).unwrap_or(0)
}
unsafe fn nav_of(id: Id) -> P {
    if id == 0 {
        return null_mut();
    }
    (0..2).find_map(|k| st().navs[k].iter().position(|&n| n == id).map(|i| nav_at(k, i))).unwrap_or(null_mut())
}
unsafe fn characters() -> Vec<P> {
    let mut v = Vec::new();
    for head in [g!(living_list), g!(living_list_inactive)] {
        let mut ch = rd::<P>(head, ew::CH_LIVE_NEXT);
        while ch != head {
            v.push(ch);
            ch = rd::<P>(ch, ew::CH_LIVE_NEXT);
        }
    }
    v
}
unsafe fn char_of(id: Id) -> P {
    st().chars.iter().find(|x| x.0 == id).map_or(null_mut(), |x| obj_from_handle(x.1))
}
unsafe fn char_id(ch: P) -> Id {
    let h = rd::<i32>(ch, CH_HANDLE);
    let s = st();
    if let Some(x) = s.chars.iter().find(|x| x.1 == h) {
        return x.0;
    }
    let id = fresh(&mut s.last_id);
    s.chars.push((id, h));
    id
}
/// The records of the level script, of the cutscene script: table, count, limit, the character's field.
unsafe fn script_table(k: usize) -> (P, *mut i32, i32, usize) {
    if k == 0 {
        (g!(script_objects), addr_of_mut!(script_object_count), 200, ls::CH_SCRIPT_OBJECT)
    } else {
        (g!(cutscene_script_objects), addr_of_mut!(cutscene_script_object_count), 32, ew::CH_CUTSCENE_OBJECT)
    }
}
unsafe fn script_of(k: usize, handle: i32) -> Option<usize> {
    let (base, n, ..) = script_table(k);
    (0..(*n).max(0) as usize).find(|i| rd::<i32>(base.wrapping_add(i * ew::SO_SIZEOF), ew::SO_HANDLE) == handle)
}
unsafe fn read_script(k: usize, handle: i32) -> Option<Script> {
    let so = script_table(k).0.wrapping_add(script_of(k, handle)? * ew::SO_SIZEOF);
    let n = rd::<i32>(so, ew::SO_NUM_ACTIONS).max(0) as usize;
    if n == 0 {
        return None;
    }
    let actions = (0..n).map(|i| {
        let a = so.wrapping_add(ew::SO_ACTIONS + i * ew::SA_SIZEOF);
        let t = rd::<u32>(a, SA_TEXT);
        Action { ty: rd(a, ew::SA_TYPE), nav: nav_id(rd(a, ew::SA_NAV)), arg0c: rd(a, SA_ARG0C), arg10: rd(a, SA_ARG10), flag14: rd(a, SA_FLAG14),
            text: (t != 0).then(|| (t, text(t as usize as *const c_char))) }
    }).collect();
    Some(Script { trigger_level: rd(so, ls::SO_TRIGGER_LEVEL), trigger: text_at(so, ls::SO_TRIGGER), hidden: rd::<u8>(so, ls::SO_HIDDEN) != 0, actions })
}
unsafe fn info_index(ch: P) -> i32 {
    ((rd::<P>(ch, ew::CH_INFO) as usize).wrapping_sub(g!(char_infos) as usize) / ew::CI_SIZEOF) as i32
}
unsafe fn read_char(ch: P) -> Chara {
    let h = rd::<i32>(ch, CH_HANDLE);
    Chara {
        name: text(crate::char_records::game::rs_char_records_get_name(ch.cast()).cast()),
        info: info_index(ch),
        ty: rd(ch, ew::CH_TYPE),
        level: rd(ch, CH_LEVEL),
        xp: rd(ch, CH_XP),
        flags: rd::<u32>(ch, ew::CH_FLAGS) & CH_FLAGS_KEPT,
        team: crate::char_records::game::rs_char_records_get_team(ch.cast()),
        nav: nav_id(rd(ch, ew::CH_START_NAV)),
        said: values().said(h),
        kept: [keep().find(h, true), keep().find(h, false)],
        scripts: [read_script(0, h), read_script(1, h)],
    }
}
unsafe fn read_place(ch: P) -> Place {
    Place { pos: rd(ch, ew::CH_POS), orient: rd(ch, ew::CH_ORIENT), layer: rd(ch, ew::CH_LAYER), inactive: rd::<u32>(ch, ew::CH_FLAGS) & CH_INACTIVE != 0 }
}
/// Not the summoned ones, nor a serpent's segments: no Save writes them.
unsafe fn is_kept(ch: P) -> bool {
    rd::<u32>(ch, ew::CH_FLAGS) & CH_SUMMONED == 0
        && !(rd::<i32>(rd::<P>(ch, ew::CH_INFO), ew::CI_SPECIES) == 0x59 && crate::boss_ai::rs_character_is_serpent_part(ch.cast()))
}
unsafe fn click_at(i: usize) -> P {
    g!(lc_entries).wrapping_add(i * ew::LC_SIZEOF)
}
unsafe fn read_click(i: usize) -> Click {
    let e = click_at(i);
    let object = rd::<P>(e, 0);
    if object.is_null() {
        return Click::default();
    }
    Click { object: object as usize, object_name: text(rd(object, ew::LO_NAME)), text: text_at(e, LC_NAME), gold: rd(e, LC_GOLD) }
}
unsafe fn door_of(object: usize) -> P {
    crate::goals_doors::rs_goals_doors_door_from_lobj((object as P).cast()).cast()
}
unsafe fn read_door(object: P) -> Door {
    let d = door_of(object as usize);
    Door { object: object as usize, object_name: text(rd(object, ew::LO_NAME)), locked: rd::<u32>(d, DI_STATE) & 8 != 0, lock: rd(d, DI_LOCK), key: rd(d, DI_KEY),
        sounds: DI_SOUNDS.map(|o| (rd::<usize>(d, o), rd::<[u8; 4]>(d, o + SR_PARAMS))) }
}
unsafe fn read_doors() -> Vec<Door> {
    let n = rd::<i32>(g!(level_s3d), S3D_NUM_MESHES).max(0) as usize;
    let base = rd::<P>(g!(level_s3d), S3D_MESHES);
    (0..n).map(|i| base.wrapping_add(i * LOBJ_SIZE)).filter(|&l| rd::<u32>(l, ew::LO_FLAGS) & 0x100 != 0 && !door_of(l as usize).is_null())
        .map(|l| read_door(l)).collect()
}
unsafe fn ambient_at(i: usize) -> P {
    g!(level_ambients).wrapping_add(i * ew::LA_SIZEOF)
}
unsafe fn read_ambients() -> Vec<Ambient> {
    (0..level_ambient_count.max(0) as usize).map(|i| {
        let e = rd::<i32>(ambient_at(i), ew::LA_EMITTER);
        let pos = rd(ambient_at(i), ew::LA_POS);
        if e < 0 {
            return Ambient { pos, ..Default::default() };
        }
        let s = g!(sounds).wrapping_offset(es::sound_emitter_get_sound(e) as isize * ew::SS_SIZEOF as isize);
        Ambient { pos, sound: text_at(s, 0), numbers: SND_NUMBERS.map(|o| rd(s, o)), delay_ms: es::sound_emitter_get_repeat_delay(e) }
    }).collect()
}
unsafe fn item_at(i: usize) -> P {
    g!(level_items).wrapping_add(i * ew::LIT_SIZEOF)
}
/// Whether a level item belongs to the open script (the others' navpoint is what the slot held before).
unsafe fn item_is_here(li: P) -> bool {
    _stricmp(li.wrapping_add(ew::LIT_SCRIPT) as *const c_char, g!(level_info).wrapping_add(ew::LI_SCRIPT_NAME) as *const c_char) == 0
}
unsafe fn item_objects() -> Vec<P> {
    let head = g!(obj_active_list);
    let mut v = Vec::new();
    let mut o = rd::<P>(head, OBJ_NEXT);
    while o != head {
        if rd::<i32>(o, OBJ_TYPE) == 3 {
            v.push(o);
        }
        o = rd::<P>(o, OBJ_NEXT);
    }
    v
}
unsafe fn read_items() -> Vec<Item> {
    let n = level_item_count.max(0) as usize;
    let lying: Vec<i32> = if n > 0 { item_objects().into_iter().map(|o| rd(o, IO_LEVEL_ITEM)).collect() } else { Vec::new() };
    (0..n).map(|i| {
        let li = item_at(i);
        let ty = rd::<P>(li, LI_TYPE);
        Item {
            name: text_at(li, 0), script: text_at(li, ew::LIT_SCRIPT), ty: ty as usize, type_name: if ty.is_null() { Vec::new() } else { text(rd(ty, 0)) },
            count: rd(li, LI_COUNT), nav: if item_is_here(li) { nav_id(rd(li, ew::LIT_NAVPOINT)) } else { 0 }, flag_level: rd(li, LI_FLAG_LEVEL),
            flag: text_at(li, LI_FLAG), has: savegame_item_has(g!(savegame_state), li as *const c_char) != 0, lies: lying.contains(&(i as i32)),
        }
    }).collect()
}
/// What a Save can write now. The ids must fit the tables (`sync`).
unsafe fn read_doc() -> Doc {
    Doc {
        navs: [0, 1].map(|k| st().navs[k].clone().into_iter().enumerate().map(|(i, id)| read_nav(nav_at(k, i), id)).collect()),
        chars: characters().into_iter().filter(|&ch| is_kept(ch)).map(|ch| Entry { id: char_id(ch), c: read_char(ch), place: read_place(ch) }).collect(),
        clicks: (0..lc_entry_count.max(0) as usize).map(|i| read_click(i)).collect(),
        doors: read_doors(),
        ambients: read_ambients(),
        items: read_items(),
        lists: keep().ambient_lists(),
        ambients_dirty: script_ambients_dirty,
        items_dirty: script_level_items_dirty,
    }
}
/// Fits the ids to the game's tables before an action. A table with another length than after the last one: somebody else changed it, and the
/// numbers in the steps mean nothing any more.
unsafe fn sync() {
    let s = st();
    s.level = text_at(g!(level_info), ew::LI_SCRIPT_NAME);
    for k in 0..2 {
        let n = nav_table(k).1.max(0) as usize;
        if s.navs[k].len() != n {
            if s.history.len().1 > 0 && !(k == 1 && s.cutscene_new) {
                s.wrong += 1;
                s.history.clear();
            }
            s.navs[k] = (0..n).map(|_| fresh_nav(&mut s.last_id, k)).collect();
        }
    }
    s.cutscene_new = false;
    s.chars.retain(|x| !obj_from_handle(x.1).is_null());
}

// ---- One event ----

unsafe fn action_name(ty: i32) -> String {
    script_action_names.get(ty as usize).map_or(String::new(), |&n| String::from_utf8_lossy(&text(n)).into_owned())
}
/// Runs `run`, in which the player may edit something, and notes what they did; then the undo or redo they asked for.
unsafe fn guard<R>(run: impl FnOnce() -> R) -> R {
    let s = st();
    s.inside = true;
    s.saved_inside = false;
    sync();
    let epoch = s.epoch;
    let old = read_doc();
    let r = run();
    if s.epoch == epoch {
        note(&old);
    }
    s.inside = false;
    if let Some(redo) = s.request.take() {
        step(redo);
    }
    r
}
unsafe fn note(old: &Doc) {
    let s = st();
    for k in 0..2 {
        let (_, n) = nav_table(k);
        let now: Vec<Nav> = (0..n.max(0) as usize).map(|i| read_nav(nav_at(k, i), 0)).collect();
        match align(&old.navs[k], &now, &mut || fresh_nav(&mut s.last_id, k)) {
            Some(ids) => s.navs[k] = ids,
            None => {
                s.wrong += 1;
                s.history.clear();
                s.navs[k].clear();
                return;
            }
        }
    }
    // (a Save gives a borrowed ambient navpoint another name: no action of the player's)
    if !s.saved_inside {
        s.history.push(diff(old, &read_doc()), mouse_is_down(0), &|ty| action_name(ty));
    }
}
/// The name box holds a text that the next call of navpoint_set_name writes.
unsafe fn name_waits() -> bool {
    let sel = &*addr_of!(script_editor_sel);
    if !script_editor_ui_created || sel.object.is_null() {
        return false;
    }
    let name = match sel.kind {
        ew::PICK_CHARACTER => text(crate::char_records::game::rs_char_records_get_name(sel.object.cast()).cast()),
        ew::PICK_NAVPOINT => text_at(sel.object, 0),
        _ => return false,
    };
    text(crate::ui_widgets::rs_ui_widgets_ib_get_text(g!(script_editor_name_inputbox).cast()).cast_const().cast()).trim_ascii() != &name[..]
}
/// The windows' turn (input_os.rs): `key` 0 without a key.
pub unsafe fn on_windows(key: i32, run: impl FnOnce() -> i32) -> i32 {
    if !on() || st().inside {
        return run();
    }
    let s = st();
    let down = mouse_is_down(0) || mouse_is_down(1) || mouse_was_pressed(0) || mouse_was_pressed(1);
    let look = key != 0 || down || s.mouse_down;
    if !down && s.mouse_down {
        s.history.seal();
    }
    s.mouse_down = down;
    if look { guard(run) } else { run() }
}
/// The frame's turn (editor_world.rs): hover, buttons, the mouse in the world.
pub unsafe fn on_world(run: impl FnOnce()) {
    if !on() || st().inside {
        return run();
    }
    if mouse_is_down(0) || mouse_was_pressed(0) || mouse_was_pressed(1) || name_waits() { guard(run) } else { run() }
}
/// The console's remove_nav.
pub unsafe fn on_command(run: impl FnOnce()) {
    if !on() || st().inside { run() } else { guard(run) }
}

// ---- What the game and the editor tell ----

/// The level's script is read (a level entered, a game loaded, the editor's Load).
pub unsafe fn level_read() {
    crate::editor_levels::level_read();
    crate::editor_place::level_read();
    let s = st();
    if s.history.any_unsaved() && !s.confirmed && s.lost.is_none() {
        s.lost = Some(core::mem::take(&mut s.level));
    }
    s.history.clear();
    s.navs = [Vec::new(), Vec::new()];
    s.epoch += 1;
    s.tables = [NO_TABLE, NO_TABLE];
    s.undone = false;
}
/// The editor's own jump to another level: the question about the changes was answered.
pub unsafe fn forget() {
    st().history.clear();
}
pub unsafe fn any_unsaved() -> bool {
    st().history.any_unsaved()
}
/// A cutscene script was loaded or taken away.
pub unsafe fn cutscene_changed() {
    crate::editor_place::cutscene_read();
    let s = st();
    s.history.cutscene_gone();
    s.navs[1].clear();
    s.cutscene_new = true;
    s.epoch += 1;
}
pub unsafe fn saved(level: bool) {
    let s = st();
    s.saved_inside = true;
    s.history.saved(if level { &[eh::LEVEL, eh::AMBIENTS, eh::ITEMS] } else { &[eh::CUTSCENE] });
}
/// The text a table is rewritten from: `disk`, or after an undo the one before this level's first Save, if nobody else wrote the file since.
/// The second value: as it is (every change was undone).
pub unsafe fn table_text(items: bool, disk: Vec<u8>) -> (Vec<u8>, bool) {
    if !on() {
        return (disk, false);
    }
    let s = st();
    let t = &mut s.tables[items as usize];
    t.read = disk;
    if s.undone && t.known && t.read == t.last {
        return (t.first.clone(), s.history.now[if items { eh::ITEMS } else { eh::AMBIENTS }] == 0);
    }
    (t.read.clone(), false)
}
/// After a Save: what the table is now.
pub unsafe fn table_saved(items: bool, now: Option<Vec<u8>>) {
    if !on() {
        return;
    }
    let t = &mut st().tables[items as usize];
    if !t.known || t.read != t.last {
        t.first = core::mem::take(&mut t.read);
    }
    t.known = now.is_some();
    t.last = now.unwrap_or_default();
}

// ---- Undo and redo ----

unsafe fn step(redo: bool) {
    let s = st();
    let words = if redo { ("Redone", "redo") } else { ("Undone", "undo") };
    let Some(d) = s.history.next(redo) else {
        return status(&format!("Nothing to {}.", words.1));
    };
    let label = if redo { s.history.redo_step() } else { s.history.undo_step() }.map(|x| x.label.clone()).unwrap_or_default();
    // the window's old text must not go into the next thing that is selected
    let sel = addr_of_mut!(script_editor_sel);
    let picked = match (*sel).kind {
        ew::PICK_CHARACTER => char_id((*sel).object),
        ew::PICK_NAVPOINT => nav_id((*sel).object),
        _ => 0,
    };
    let kind = (*sel).kind;
    apply(&d);
    s.history.moved(redo);
    s.undone = true;
    let t = d.touches();
    if t[eh::AMBIENTS] {
        script_ambients_dirty = s.history.unsaved(eh::AMBIENTS);
    }
    if t[eh::ITEMS] {
        script_level_items_dirty = s.history.unsaved(eh::ITEMS);
    }
    s.wrong += !holds(&d) as u32;
    select_again(kind, picked);
    status(&format!("{}: {label}", words.0));
}
unsafe fn status(t: &str) {
    es::script_editor_set_status(c(t).as_ptr() as *mut c_char);
}
unsafe fn select_again(kind: i32, id: Id) {
    let sel = addr_of_mut!(script_editor_sel);
    (*addr_of_mut!(script_editor_hover)).kind = ew::PICK_NONE;
    es::ui_button_set_latched(g!(script_editor_new_button).cast(), false);
    es::ui_button_set_latched(g!(script_editor_change_button).cast(), false);
    script_editor_lists_dirty = false;
    if !matches!(kind, ew::PICK_CHARACTER | ew::PICK_NAVPOINT) {
        return;
    }
    let object = if kind == ew::PICK_NAVPOINT { nav_of(id) } else { char_of(id) };
    (*sel).kind = ew::PICK_NONE; // clear_selection writes the name box into the selection
    es::script_editor_clear_selection();
    if !object.is_null() {
        (*sel).kind = kind;
        (*sel).object = object;
        es::script_editor_focus_selection();
        es::script_editor_show_selection_panel();
    }
}
/// The change is in the game as wanted.
unsafe fn holds(d: &Delta) -> bool {
    let now = read_doc();
    let list = |ch: &Vec<Change<Nav>>, v: &Vec<Nav>| ch.iter().all(|x| match (&x.before, &x.after) {
        (_, Some(n)) => v.contains(n),
        (Some(n), None) => !v.iter().any(|m| m.id == n.id),
        _ => true,
    });
    list(&d.navs[0], &now.navs[0]) && list(&d.navs[1], &now.navs[1])
        && d.chars.iter().all(|x| now.chars.iter().find(|e| e.id == x.id).map(|e| &e.c) == x.after.as_ref())
        && d.doors.iter().all(|x| x.after.as_ref().is_none_or(|a| now.doors.contains(a)))
        && d.items.iter().all(|x| x.after.as_ref().is_none_or(|a| now.items.contains(a)))
        && d.clicks.iter().all(|x| now.clicks.get(x.at) == x.after.as_ref())
        && d.ambients.as_ref().is_none_or(|x| now.ambients == x.1) && d.lists.as_ref().is_none_or(|x| now.lists == x.1)
}

unsafe fn apply(d: &Delta) {
    for x in &d.chars {
        if x.after.is_none() {
            delete_char(x.id);
        }
    }
    for k in 0..2 {
        for x in &d.navs[k] {
            match (&x.before, &x.after) {
                (None, Some(n)) => insert_nav(k, x.at, n),
                (Some(a), Some(b)) => change_nav(nav_of(b.id), a, b),
                _ => {}
            }
        }
    }
    for x in &d.chars {
        if let (None, Some(ch)) = (&x.before, &x.after) {
            create_char(x, ch);
        }
    }
    for x in &d.chars {
        if let (Some(a), Some(b)) = (&x.before, &x.after) {
            let ch = char_of(x.id);
            if !ch.is_null() {
                change_char(ch, a, b);
            }
        }
    }
    for x in &d.clicks {
        put_click(x);
    }
    for x in &d.doors {
        if let (Some(a), Some(b)) = (&x.before, &x.after) {
            change_door(a, b);
        }
    }
    if let Some((_, to)) = &d.ambients {
        put_ambients(to);
    }
    for x in &d.items {
        put_item(x);
    }
    if let Some((_, to)) = &d.lists {
        keep().set_ambient_lists(to.clone());
    }
    for k in 0..2 {
        for x in &d.navs[k] {
            if x.after.is_none() {
                remove_nav(k, x.at);
            }
        }
    }
}

// Navpoints: the records move and their references with them, as when the editor deletes one.
unsafe fn insert_nav(k: usize, at: usize, n: &Nav) {
    let count = nav_table(k).1.max(0) as usize;
    let at = at.min(count);
    for i in (at..count).rev() {
        es::script_replace_navpoint_references(nav_at(k, i).cast(), nav_at(k, i + 1).cast());
        core::ptr::copy(nav_at(k, i), nav_at(k, i + 1), ew::NP_SIZEOF);
    }
    let np = nav_at(k, at);
    put_text(np, ew::NP_NAME, &n.name);
    wr(np, ew::NP_LEVEL_ITEM, -1i32);
    wr(np, ew::NP_TYPE, n.ty);
    change_nav(np, &Nav { heading: f32::NAN, ground: f32::NAN, pos: [f32::NAN; 3], layer: i32::MIN, name: n.name.clone(), ..n.clone() }, n);
    *if k == 0 { addr_of_mut!(navpoint_count) } else { addr_of_mut!(cutscene_navpoint_count) } += 1;
    st().navs[k].insert(at, n.id);
}
unsafe fn remove_nav(k: usize, at: usize) {
    let count = nav_table(k).1.max(0) as usize;
    if at >= count {
        return;
    }
    for i in at..count - 1 {
        es::script_replace_navpoint_references(nav_at(k, i + 1).cast(), nav_at(k, i).cast());
        core::ptr::copy(nav_at(k, i + 1), nav_at(k, i), ew::NP_SIZEOF);
    }
    // the free slot forgets the name: a new navpoint is counted before it looks for a free name, and would take the slot's old one for a used one
    wr::<u8>(nav_at(k, count - 1), ew::NP_NAME, 0);
    *if k == 0 { addr_of_mut!(navpoint_count) } else { addr_of_mut!(cutscene_navpoint_count) } -= 1;
    st().navs[k].remove(at);
}
unsafe fn change_nav(np: P, a: &Nav, b: &Nav) {
    if np.is_null() {
        return;
    }
    if a.name != b.name {
        put_text(np, ew::NP_NAME, &b.name);
    }
    if a.pos != b.pos {
        wr(np, ew::NP_POS, b.pos);
    }
    if a.heading != b.heading {
        wr(np, ew::NP_HEADING, b.heading);
    }
    if a.ground != b.ground {
        wr(np, ew::NP_GROUND, b.ground);
    }
    if a.layer != b.layer {
        wr(np, ew::NP_LAYER, b.layer);
    }
}

unsafe fn delete_char(id: Id) {
    let ch = char_of(id);
    if ch.is_null() {
        return;
    }
    put_script(0, ch, None);
    put_script(1, ch, None);
    if rd::<P>(g!(game_camera), ew::CAM_TARGET) == ch {
        crate::camera::rs_camera_set_target(g!(game_camera).cast(), cur_character.cast());
    }
    crate::char_records::game::rs_char_records_deinit(ch.cast());
    st().chars.retain(|x| x.0 != id);
}
unsafe fn living() -> Vec<P> {
    let head = g!(living_list);
    let (mut v, mut q) = (Vec::new(), rd::<P>(head, ew::CH_LIVE_NEXT));
    while q != head {
        v.push(q);
        q = rd(q, ew::CH_LIVE_NEXT);
    }
    v
}
/// A deleted character comes back: as the script's reader makes one (`script_parse_objects`), where it stood.
unsafe fn create_char(x: &CharChange, to: &Chara) {
    let p = &x.place;
    let there = living();
    let ch = crate::characters::rs_living_entity_create(to.ty, to.info, p.pos.as_ptr().cast(), p.orient.as_ptr().cast(), true, p.layer, to.level as i32, 0, false);
    if ch.is_null() {
        return;
    }
    // a Ghost Rider brings servants when it is made: the ones from the first time still stand there, or are steps of their own
    for q in living() {
        if q != ch && !there.contains(&q) {
            crate::char_records::game::rs_char_records_deinit(q.cast());
        }
    }
    st().chars.push((x.id, rd(ch, CH_HANDLE)));
    wr(ch, ew::CH_START_NAV, nav_of(to.nav));
    // its place in the list is its place in the file
    let before = if x.prev == 0 { g!(living_list) } else { char_of(x.prev) };
    let in_list = |q: P| {
        let head = g!(living_list);
        let mut i = head;
        loop {
            if i == q {
                return true;
            }
            i = rd::<P>(i, ew::CH_LIVE_NEXT);
            if i == head {
                return false;
            }
        }
    };
    if !before.is_null() && before != ch && in_list(before) {
        let (n, q) = (rd::<P>(ch, ew::CH_LIVE_NEXT), rd::<P>(ch, ew::CH_LIVE_PREV));
        wr(q, ew::CH_LIVE_NEXT, n);
        wr(n, ew::CH_LIVE_PREV, q);
        let next = rd::<P>(before, ew::CH_LIVE_NEXT);
        wr(ch, ew::CH_LIVE_PREV, before);
        wr(ch, ew::CH_LIVE_NEXT, next);
        wr(before, ew::CH_LIVE_NEXT, ch);
        wr(next, ew::CH_LIVE_PREV, ch);
    }
    // everything a new one has differently
    let mut has = read_char(ch);
    has.team = -1;
    has.scripts = [None, None];
    has.level = to.level.wrapping_add(1);
    change_char(ch, &has, to);
    if ls::rs_ls_common_cb_species_is_hero(rd(rd::<P>(ch, ew::CH_INFO), ew::CI_SPECIES)) != 0 {
        'found: for list in [g!(party_list), g!(player_list_other)] {
            let mut q = rd::<P>(list, ls::PL_NEXT);
            while q != list {
                let t = living_from_handle(rd(q, ls::PL_HANDLE));
                if !t.is_null() && rd::<P>(t, ew::CH_INFO) != null_mut() && info_index(t) == to.info {
                    crate::ls_common::internal::rs_ls_common_script_object_copy_from_template(t, ch);
                    break 'found;
                }
                q = rd::<P>(q, ls::PL_NEXT);
            }
        }
    } else if let Some(prop) = &to.kept[0].prop {
        let ty = ls::rs_ls_common_cb_item_type_find(CString::new(&prop[..]).unwrap_or_default().as_ptr());
        if ty >= 0 {
            crate::ls_common::internal::equip_and_free(ch, 5, ls::rs_ls_common_cb_item_create_weapon(ty));
        }
    }
    if p.inactive {
        crate::char_motion::rs_char_motion_set_ai_active(ch.cast(), 0);
    }
}
unsafe fn change_char(ch: P, a: &Chara, b: &Chara) {
    use crate::char_records::game as cr;
    let h = rd::<i32>(ch, CH_HANDLE);
    if a.team != b.team {
        cr::rs_char_records_set_team(ch.cast(), b.team);
    }
    if a.name != b.name {
        cr::rs_char_records_set_name(ch.cast(), CString::new(&b.name[..]).unwrap_or_default().as_ptr());
    }
    if a.ty != b.ty {
        wr(ch, ew::CH_TYPE, b.ty);
    }
    if a.nav != b.nav {
        wr(ch, ew::CH_START_NAV, nav_of(b.nav));
    }
    if a.flags != b.flags {
        wr(ch, ew::CH_FLAGS, rd::<u32>(ch, ew::CH_FLAGS) & !CH_FLAGS_KEPT | b.flags);
    }
    if a.level != b.level || a.xp != b.xp {
        wr(ch, CH_LEVEL, b.level);
        wr(ch, CH_XP, b.xp);
        cr::rs_char_records_scale_stats(ch.cast());
    }
    if a.said != b.said {
        values().put(h, b.said);
    }
    for k in 0..2 {
        if a.kept[k] != b.kept[k] {
            keep().object(h, k == 0, b.kept[k].clone(), &|_| true);
        }
        if a.scripts[k] != b.scripts[k] {
            put_script(k, ch, b.scripts[k].as_ref());
        }
    }
}
unsafe fn put_script(k: usize, ch: P, to: Option<&Script>) {
    let (base, count, max, field) = script_table(k);
    let h = rd::<i32>(ch, CH_HANDLE);
    let at = |i: usize| base.wrapping_add(i * ew::SO_SIZEOF);
    let found = script_of(k, h);
    let Some(to) = to else {
        // the record goes, as when the last action is deleted (editor_files.rs)
        let Some(i) = found else { return };
        core::ptr::copy(at(i + 1), at(i), ew::SO_SIZEOF * ((*count).max(1) as usize - i - 1));
        *count -= 1;
        for c in characters() {
            wr(c, field, crate::editor_logic::index_after_removal(rd(c, field), i as i32));
        }
        if !script_editor_cur_script.is_null() {
            script_editor_cur_script = null_mut();
            script_editor_cur_action = null_mut();
        }
        return;
    };
    let i = match found {
        Some(i) => i,
        None => {
            // the record of a character who is gone, else a new one
            let i = (0..(*count).max(0) as usize).find(|&i| obj_from_handle(rd(at(i), ew::SO_HANDLE)).is_null()).unwrap_or((*count).max(0) as usize);
            if i as i32 >= max {
                return;
            }
            *count = (*count).max(i as i32 + 1);
            let so = at(i);
            wr(so, ew::SO_HANDLE, h);
            wr(so, ew::SO_CUR_ACTION, -1i32);
            wr(so, ls::SO_END_MODE, if k == 1 { 2i32 } else { 0 });
            ls::rs_ls_common_cb_timer_invalidate(so.wrapping_add(ls::SO_TIMER).cast());
            wr(so, ls::SO_PATH, null_mut::<u8>());
            wr(so, ls::SO_SUSPENDED, 0u8);
            i
        }
    };
    let so = at(i);
    wr(ch, field, i as i32);
    wr(so, ls::SO_TRIGGER_LEVEL, to.trigger_level);
    put_text(so, ls::SO_TRIGGER, &to.trigger);
    wr(so, ls::SO_HIDDEN, to.hidden as u8);
    wr(so, ew::SO_NUM_ACTIONS, to.actions.len() as i32);
    if rd::<i32>(so, ew::SO_CUR_ACTION) >= to.actions.len() as i32 {
        wr(so, ew::SO_CUR_ACTION, to.actions.len() as i32 - 1);
    }
    for (i, x) in to.actions.iter().enumerate() {
        let a = so.wrapping_add(ew::SO_ACTIONS + i * ew::SA_SIZEOF);
        wr(a, ew::SA_TYPE, x.ty);
        wr(a, ew::SA_NAV, nav_of(x.nav));
        wr(a, SA_ARG0C, x.arg0c);
        wr(a, SA_ARG10, x.arg10);
        wr(a, SA_FLAG14, x.flag14);
        // the text's own place in the pool: it held this text before, so it is long enough
        wr(a, SA_TEXT, x.text.as_ref().map_or(0, |t| t.0));
        if let Some((p, t)) = &x.text {
            put_text(*p as usize as P, 0, t);
        }
    }
}

unsafe fn put_click(x: &Change<Click>) {
    let n = lc_entry_count.max(0) as usize;
    match &x.after {
        None if x.at + 1 == n => lc_entry_count -= 1,
        None => wr(click_at(x.at), 0, null_mut::<u8>()),
        Some(to) => {
            let e = click_at(x.at);
            if rd::<usize>(e, 0) != to.object {
                wr(e, LC_FLAGS, 0u8);
            }
            wr(e, 0, to.object);
            if to.object != 0 {
                put_text(e, LC_NAME, &to.text);
                wr(e, LC_GOLD, to.gold);
            }
            lc_entry_count = lc_entry_count.max(x.at as i32 + 1);
        }
    }
}
unsafe fn change_door(a: &Door, b: &Door) {
    let d = door_of(b.object);
    if a.locked != b.locked {
        wr(d, DI_STATE, if b.locked { rd::<u32>(d, DI_STATE) | 8 } else { rd::<u32>(d, DI_STATE) & !8 });
        let (mut open, mut locked) = (false, false);
        two_stage_get(g!(savegame_state).cast(), &mut open, &mut locked, b.object as *mut c_void);
        two_stage_set(g!(savegame_state).cast(), open, b.locked, b.object as *mut c_void);
    }
    if a.lock != b.lock {
        wr(d, DI_LOCK, b.lock);
    }
    if a.key != b.key {
        wr(d, DI_KEY, b.key);
    }
    for k in 0..2 {
        if a.sounds[k] != b.sounds[k] {
            let r = d.wrapping_add(DI_SOUNDS[k]);
            wr(r, 0, b.sounds[k].0);
            wr(r, SR_PARAMS, b.sounds[k].1);
            wr(r, SR_HANDLE, -1i32);
            if b.sounds[k].0 != 0 {
                crate::game_sound::rs_game_sound_sound_ref_load(r.cast(), false);
            }
        }
    }
}
unsafe fn put_ambients(to: &[Ambient]) {
    let same = |a: &Ambient, b: &Ambient| Ambient { pos: [0.0; 3], ..a.clone() } == Ambient { pos: [0.0; 3], ..b.clone() };
    let now = read_ambients();
    if now.len() == to.len() && now.iter().zip(to).all(|(a, b)| same(a, b)) {
        // only moved
        for (i, b) in to.iter().enumerate().filter(|(i, b)| now[*i].pos != b.pos) {
            wr(ambient_at(i), ew::LA_POS, b.pos);
            sound_emitter_update_position(rd(ambient_at(i), ew::LA_EMITTER), b.pos.as_ptr(), [0f32; 3].as_ptr(), 1.75);
        }
        return;
    }
    let (go, come) = eh::exchange(&now, to);
    for i in go.into_iter().rev() {
        level_ambient_remove(i as i32);
    }
    for b in come.into_iter().map(|i| &to[i]).filter(|b| !b.sound.is_empty()) {
        let snd = snd_get_handle(CString::new(&b.sound[..]).unwrap_or_default().as_ptr(), b.numbers[0], b.numbers[1], b.numbers[2], 0, false);
        if snd >= 0 {
            level_ambient_add(snd, b.pos.as_ptr() as *mut c_void, b.delay_ms);
        }
    }
    // in their old order: of two at one place the first counts
    for (i, b) in to.iter().enumerate() {
        if let Some(j) = read_ambients().iter().skip(i).position(|a| a == b).filter(|&j| j > 0) {
            core::ptr::swap_nonoverlapping(ambient_at(i), ambient_at(i + j), ew::LA_SIZEOF);
        }
    }
}
unsafe fn put_item(x: &Change<Item>) {
    let i = x.at;
    let n = level_item_count.max(0) as usize;
    let here = |id: Id| nav_place(nav_of(id)).filter(|p| p.0 == 0).is_some();
    match (&x.before, &x.after) {
        (Some(a), None) => {
            crate::editor_windows::delete_level_item_object(i as i32);
            if a.has {
                savegame_item_remove(g!(savegame_state).cast(), CString::new(&a.name[..]).unwrap_or_default().as_ptr());
            }
            core::ptr::copy(item_at(i + 1), item_at(i), ew::LIT_SIZEOF * (n - i - 1));
            level_item_count -= 1;
            crate::editor_windows::level_item_removed(i as i32);
        }
        (None, Some(b)) => {
            core::ptr::copy(item_at(i), item_at(i + 1), ew::LIT_SIZEOF * (n - i));
            level_item_count += 1;
            for k in 0..navpoint_count.max(0) as usize {
                let v = rd::<i32>(nav_at(0, k), ew::NP_LEVEL_ITEM);
                wr(nav_at(0, k), ew::NP_LEVEL_ITEM, v + (v >= i as i32) as i32);
            }
            for o in item_objects() {
                let v = rd::<i32>(o, IO_LEVEL_ITEM);
                wr(o, IO_LEVEL_ITEM, v + (v >= i as i32) as i32);
            }
            let li = item_at(i);
            core::ptr::write_bytes(li, 0, ew::LIT_SIZEOF);
            put_text(li, 0, &b.name);
            put_text(li, ew::LIT_SCRIPT, &b.script);
            put_text(li, LI_FLAG, &b.flag);
            wr(li, LI_FLAG_LEVEL, b.flag_level);
            wr(li, ew::LIT_NAVPOINT, nav_of(b.nav));
            if here(b.nav) {
                wr(nav_of(b.nav), ew::NP_LEVEL_ITEM, i as i32);
            }
            if b.has {
                savegame_item_add(g!(savegame_state), li as *const c_char);
            }
            fill_item(i, b);
        }
        (Some(_), Some(b)) => {
            crate::editor_windows::delete_level_item_object(i as i32);
            fill_item(i, b);
        }
        _ => {}
    }
}
unsafe fn fill_item(i: usize, b: &Item) {
    let li = item_at(i);
    wr(li, LI_TYPE, b.ty);
    wr(li, LI_COUNT, b.count);
    if b.lies && b.ty != 0 && !nav_of(b.nav).is_null() {
        crate::editor_windows::spawn_level_item(li.cast(), i as i32);
    }
}

// ---- The bar's strip: Undo, Redo and what they will do ----

#[repr(C, align(16))]
struct Store<const N: usize>([u8; N]);
static mut WINDOW: Store<0x568> = Store([0; 0x568]);
static mut UNDO: Store<0x498> = Store([0; 0x498]);
static mut REDO: Store<0x498> = Store([0; 0x498]);
static mut LEVELS: Store<0x498> = Store([0; 0x498]);
static mut TEXT: Store<0x420> = Store([0; 0x420]);
static mut SHOWN: String = String::new();
static mut CREATED: bool = false;

unsafe extern "C" fn undo_cb(event: i32, value: i32) -> bool {
    pressed(event, value, 0, || st().request = Some(false))
}
unsafe extern "C" fn redo_cb(event: i32, value: i32) -> bool {
    pressed(event, value, 1, || st().request = Some(true))
}
fn pressed(event: i32, value: i32, id: i32, f: impl FnOnce()) -> bool {
    if value != id || event != ew::UI_EVENT_PRESSED {
        return false;
    }
    f();
    true
}
pub(crate) unsafe fn small_button(b: P, w: P, x: i32, y: i32, width: i32, id: i32, t: &CStr, key: i32, cb: unsafe extern "C" fn(i32, i32) -> bool) {
    ui_button_create(b, w, x, y, width, 0x10, id, 0, false);
    ui_button_set_text(b, t.as_ptr());
    ui_gadget_set_hotkey(b.cast(), key, 0);
    wr(b, UI_CALLBACK, cb as usize);
    wr(b, UI_FONT_BUTTON, font_small);
}
/// After the editor's own windows (editor_windows.rs).
pub unsafe fn create_ui() {
    if !on() || CREATED {
        return;
    }
    CREATED = true;
    let w = g!(WINDOW);
    ui_window_ctor(w);
    // above "Level time", and left of the windows for a new thing and an action's type (0x14a), whose buttons it would cover
    ui_window_init(w, 0, 0x182, 0x146, 0x12, -99998, 1);
    for (b, x, id, t, key, cb) in [(g!(UNDO), 0, 0, c"Undo", KEY_UNDO, undo_cb as unsafe extern "C" fn(i32, i32) -> bool), (g!(REDO), 0x2d, 1, c"Redo", KEY_REDO, redo_cb),
                                   (g!(LEVELS), 0x5a, 2, c"Levels", 0, crate::editor_levels::levels_cb)] {
        ui_button_ctor(b);
        small_button(b, w, x, 1, 0x2a, id, t, key, cb);
    }
    crate::editor_levels::create_ui();
    crate::editor_place::create_ui();
    ui_static_ctor(g!(TEXT));
    ui_static_create(g!(TEXT), w, 0x8a, 3, 0xba, 0x0e, 2, false);
    wr(g!(TEXT), UI_FONT_STATIC, font_small);
    SHOWN = String::from("?");
}
/// When the editor closes.
pub unsafe fn close_ui() {
    if CREATED {
        CREATED = false;
        crate::editor_levels::close_ui();
        crate::editor_place::close_ui();
        crate::ui_window::rs_ui_window_dtor(g!(WINDOW).cast());
    }
}
/// Each editor frame, before the windows are drawn.
pub unsafe fn frame() {
    if !on() || !CREATED {
        return;
    }
    crate::editor_place::frame();
    let s = st();
    let short = |x: Option<&eh::Step>, n: usize| x.map(|x| if x.label.chars().count() > n { x.label.chars().take(n - 2).chain("..".chars()).collect() } else { x.label.clone() });
    // what Undo takes back; with nothing left to undo, what Redo does
    let t = match (short(s.history.undo_step(), 26), short(s.history.redo_step(), 26)) {
        (Some(u), _) => format!("Undo: {u}"),
        (None, Some(r)) => format!("Redo: {r}"),
        _ => String::new(),
    };
    if t != SHOWN {
        ui_static_set_text(g!(TEXT), c(&t).as_ptr());
        SHOWN = t;
    }
    if let Some(level) = s.lost.take() {
        let t = format!("The changes to \"{}\" were not saved: the level was left.", String::from_utf8_lossy(&level));
        dialog("Script editor", &t, 0, None);
    }
}

// ---- Questions before changes go ----

type Cb = unsafe extern "C" fn(i32, i32) -> bool;
/// The dialog's window lies over the others and takes the keys.
pub(crate) unsafe fn dialog(title: &str, t: &str, buttons: i32, yes: Option<Cb>) {
    let width = crate::editor_levels::dialog_width(t);
    let (title, t) = (c(title), c(t));
    let yes = yes.map_or(core::ptr::null(), |f| f as *const c_void);
    es::editor_dialog_show(width, title.as_ptr() as *mut c_char, t.as_ptr() as *mut c_char, buttons, yes, core::ptr::null(), core::ptr::null(), 0xb);
}
/// `what` would throw changes away: true, and the question stands on the screen. Its Yes calls `again`, which asks no more.
unsafe fn held(unsaved: bool, what: &str, again: Cb) -> bool {
    let s = st();
    if !on() || !unsaved || s.confirmed {
        return false;
    }
    dialog("Unsaved changes", what, 3, Some(again));
    true
}
/// Runs what a question held back.
unsafe fn confirmed(event: i32, f: impl FnOnce()) -> bool {
    if event == ew::UI_EVENT_PRESSED {
        st().confirmed = true;
        f();
        st().confirmed = false;
    }
    false
}
/// Load in the load window: a level script takes everything, a cutscene script the open cutscene script's changes.
pub unsafe fn holds_load(level: bool) -> bool {
    unsafe extern "C" fn yes(event: i32, _: i32) -> bool {
        confirmed(event, || {
            if es::script_editor_load_selected_script() {
                crate::ui_widgets::rs_ui_widgets_el_set_disabled(g!(script_editor_load_window).cast(), true);
            }
        })
    }
    let h = &st().history;
    if let (Some(q), false) = (crate::editor_place::unseen(level), h.any_unsaved()) {
        return held(true, &q, yes);
    }
    if level {
        held(h.any_unsaved(), "The changes that are not saved will be lost. Load the script?", yes)
    } else {
        held(h.unsaved(eh::CUTSCENE), "The changes to the cutscene script that are not saved will be lost. Load the other one?", yes)
    }
}
/// A double-click with the right button on "Cutscene Script" takes the cutscene script away.
pub unsafe fn holds_cutscene_unload() -> bool {
    unsafe extern "C" fn yes(event: i32, _: i32) -> bool {
        confirmed(event, || { es::script_editor_cutscene_button_cb(0xf, 0xd); })
    }
    held(st().history.unsaved(eh::CUTSCENE), "The changes to the cutscene script that are not saved will be lost. Take it away?", yes)
}
/// Ctrl+Z and Ctrl+Y are the editor's (hud.rs).
pub fn is_key(key: i32) -> bool {
    matches!(key, KEY_UNDO | KEY_REDO) && unsafe { on() }
}
/// The editor's key closed it, which takes the cutscene script away: it stays open with the question.
pub unsafe fn holds_close() -> bool {
    unsafe extern "C" fn yes(event: i32, _: i32) -> bool {
        confirmed(event, || {
            game_flags &= !0x80;
            st().asking = true; // the close comes with the next frame
        })
    }
    if !on() || !script_editor_ui_created || core::mem::take(&mut st().asking) || !st().history.unsaved(eh::CUTSCENE) {
        return false;
    }
    if !held(true, "Closing the editor takes the cutscene script away, and its changes are not saved. Close it?", yes) {
        return false;
    }
    game_flags |= 0x80;
    true
}
/// Ambient sounds are not read again by the editor's Load: what one hears then differs from the file, and the next Save must write it.
pub unsafe fn ambients_unsaved() -> bool {
    on() && script_ambients_dirty
}

// ---- For the tests (the agent's `editor` command) ----

pub unsafe fn report() -> String {
    let s = st();
    let (at, n) = s.history.len();
    let l = |x: Option<&eh::Step>| x.map_or(String::from("-"), |x| x.label.clone());
    format!("editor: steps {at} of {n}, {} bytes, unsaved {:?}, wrong {}, undo [{}], redo [{}]", s.history.bytes(), [0, 1, 2, 3].map(|k| s.history.unsaved(k) as u8),
            s.wrong, l(s.history.undo_step()), l(s.history.redo_step()))
}
/// Undo (`redo` false) or redo, as the buttons do.
pub unsafe fn request(redo: bool) {
    st().request = Some(redo);
    guard(|| ());
}
pub unsafe fn as_action(run: impl FnOnce()) {
    guard(run);
    st().history.seal();
}
pub unsafe fn doc() -> Doc {
    sync();
    read_doc()
}
pub fn steps() -> (usize, usize) {
    unsafe { st().history.len() }
}
pub fn labels() -> Vec<String> {
    unsafe { st().history.labels() }
}
pub fn bytes() -> usize {
    unsafe { st().history.bytes() }
}
pub unsafe fn label(redo: bool) -> String {
    let h = &st().history;
    if redo { h.redo_step() } else { h.undo_step() }.map_or(String::new(), |s| s.label.clone())
}
pub unsafe fn nav_record(k: usize, i: usize) -> P {
    nav_at(k, i)
}
pub unsafe fn char_record(id: Id) -> P {
    char_of(id)
}
/// The level's objects that are no doors.
pub unsafe fn level_objects() -> Vec<P> {
    let n = rd::<i32>(g!(level_s3d), S3D_NUM_MESHES).max(0) as usize;
    let base = rd::<P>(g!(level_s3d), S3D_MESHES);
    (0..n).map(|i| base.wrapping_add(i * LOBJ_SIZE)).filter(|&l| rd::<u32>(l, ew::LO_FLAGS) & 0x100 == 0 && !rd::<P>(l, ew::LO_NAME).is_null()).collect()
}
