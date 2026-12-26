//! Round 20 (2026-12-26, notes/r20-editor.md): the agent's `editor` commands, for the tests of the script editor's undo. Not in the C++ harness.
//!
//!   editor status            the history: steps, bytes, unsaved parts (level script, ambient sounds, items, cutscene script), steps that did not hold
//!   editor undo | redo       as the buttons do
//!   editor do KIND A B       one action of a player (kinds: `KINDS`) on things chosen by the numbers A and B, through the editor's own functions
//!   editor random SEED N P   N times: an action, or (P in 100) an undo or a redo; every state is compared with the one the history went through
//!   editor survivors SEED N P   the same sequence without comparing; prints the numbers of the actions that are still done at its end
//!   editor survived 3,8,...  gives those numbers to a new process (several lines add up)
//!   editor replay SEED N P   does only them
//!   editor kinds SEED [KIND]  each kind of action alone: the files after do, undo and redo, each saved
//!   editor all undo | redo   every step
//!   editor save [cutscene]   the Save window and its OK
//!   editor steps             the texts of the steps that are done
//!   editor levels [FROM N]    the list of the levels
//!   editor open SCRIPT [yes]  opens one (yes: the question is answered)
//!   editor size              what a snapshot and the steps take, and how long
#![allow(clippy::missing_safety_doc)]

use crate::editor_history::{Doc, Item};
use crate::editor_shared as es;
use crate::editor_undo as eu;
use crate::editor_world as ew;
use alloc::{format, string::String, vec::Vec};
use core::ffi::{c_char, c_void};
use core::ptr::addr_of_mut;
use alloc::ffi::CString;

type P = *mut u8;
extern "C" {
    static mut script_editor_hover: ew::Pick;
    static mut script_editor_sel: ew::Pick;
    static mut script_editor_mouse_ray: ew::IxRay;
    static mut script_editor_new_selection: i32;
    static mut script_editor_cur_script: P;
    static mut script_editor_cur_action: P;
    static mut script_editor_name_inputbox: u8;
    static mut script_editor_action_listbox: u8;
    static mut script_editor_action_type_listbox: u8;
    static mut script_editor_append_action_button: u8;
    static mut script_editor_insert_action_button: u8;
    static mut script_editor_delete_action_button: u8;
    static mut script_editor_action_up_button: u8;
    static mut script_editor_action_down_button: u8;
    static mut script_editor_params_window: u8;
    static mut script_editor_param_inputboxes: u8;
    static mut script_editor_delete_button: u8;
    static mut script_editor_ambient_listbox: u8;
    static mut script_editor_ambient_name_inputbox: u8;
    static mut script_editor_ambient_volume_inputbox: u8;
    static mut script_editor_ambient_ok_button: u8;
    static mut script_editor_door_locked_checkbox: u8;
    static mut script_editor_door_skill_inputbox: u8;
    static mut script_editor_door_open_sound_listbox: u8;
    static mut script_editor_door_close_sound_listbox: u8;
    static mut script_editor_door_ok_button: u8;
    static mut script_editor_door_lock_item_inputbox: u8;
    static mut script_editor_door_lock_give_checkbox: u8;
    static mut script_editor_door_lock_value_inputbox: u8;
    static mut script_editor_door_lock_ok_button: u8;
    static mut script_editor_door_lock_remove_button: u8;
    static mut script_editor_change_button: u8;
    static mut script_editor_lists_dirty: bool;
    static mut script_editor_creature_level_inputbox: u8;
    static mut script_editor_creature_friendly_radio: u8;
    static mut script_editor_creature_neutral_radio: u8;
    static mut script_editor_creature_hostile_radio: u8;
    static mut script_editor_creature_evil_radio: u8;
    static mut script_editor_creature_ok_button: u8;
    static mut script_editor_level_item_listbox: u8;
    static mut script_editor_level_item_count_inputbox: u8;
    static mut script_editor_level_item_ok_button: u8;
    static mut script_editor_save_button: u8;
    static mut script_editor_save_ok_button: u8;
    static mut script_editor_save_level_radio: u8;
    static mut script_editor_save_cutscene_radio: u8;
    static mut script_editor_save_filename_inputbox: u8;
    static mut level_info: u8;
    static path_scripts: i32;
    static path_tables: i32;
    static path_tables_levels: i32;
    #[link_name = "rs_ui_widgets_ib_get_text"] fn ib_get_text(b: P) -> *const c_char;
    static mut level_ambients: u8;
    static mut game_flags: i32;
    #[link_name = "rs_ui_widgets_ib_set_text"] fn ib_set_text(b: P, s: *const c_char) -> i32;
    #[link_name = "rs_ui_widgets_cb_set_checked"] fn cb_set_checked(b: *mut c_void, on: bool);
    #[link_name = "rs_ls_common_lc_entry_add"] fn lc_entry_add(l: P);
    #[link_name = "rs_ls_common_lc_entry_exists"] fn lc_entry_exists(l: P) -> bool;
    #[link_name = "rs_ls_common_level_ambient_find_at"] fn ambient_find_at(p: *const f32) -> i32;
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
unsafe fn id(b: P) -> i32 {
    rd(b, ew::UE_ID)
}
unsafe fn set_text(b: P, s: &str) {
    ib_set_text(b, CString::new(s).unwrap_or_default().as_ptr());
}
const LB_ENTRIES: usize = 0x318;
const LE_NEXT: usize = 0x10;
const PRESSED: i32 = 0x0c;
unsafe fn entries(l: P) -> Vec<P> {
    let head = l.wrapping_add(LB_ENTRIES);
    let mut v = Vec::new();
    let mut e = rd::<P>(head, LE_NEXT);
    while e != head {
        v.push(e);
        e = rd::<P>(e, LE_NEXT);
    }
    v
}
/// Selects an entry chosen by a number; false for an empty list.
unsafe fn choose(l: P, n: u32) -> bool {
    let v = entries(l);
    if v.is_empty() {
        return false;
    }
    es::ui_listbox_select_entry(l.cast(), v[n as usize % v.len()].cast(), true);
    true
}

pub const KINDS: [&str; 20] = ["navpoint", "creature", "delnav", "delcreature", "rename", "move", "turn", "action", "delaction", "actionup", "param", "text",
    "actionnav", "ambient", "door", "click", "creaturelevel", "item", "ambientnav", "ground"];

fn pick<T>(v: &[T], n: u32) -> Option<&T> {
    v.get(n as usize % v.len().max(1))
}
unsafe fn select(kind: i32, object: P) {
    let s = addr_of_mut!(script_editor_sel);
    (*s).kind = kind;
    (*s).object = object;
    es::script_editor_focus_selection();
    es::script_editor_show_selection_panel();
}
unsafe fn selected() -> P {
    (*addr_of_mut!(script_editor_sel)).object
}
/// One action; false when there is nothing to do it on.
unsafe fn act(kind: &str, a: u32, b: u32) -> bool {
    let d = eu::doc();
    let level_navs: Vec<P> = (0..d.navs[0].len()).filter(|&i| d.navs[0][i].ty == 0).map(|i| eu::nav_record(0, i)).collect();
    let ambient_navs: Vec<P> = (0..d.navs[0].len()).filter(|&i| d.navs[0][i].ty == 3).map(|i| eu::nav_record(0, i)).collect();
    let chars: Vec<P> = d.chars.iter().filter(|e| matches!(e.c.ty, 4 | 5 | 9)).map(|e| eu::char_record(e.id)).collect();
    let hover = addr_of_mut!(script_editor_hover);
    (*hover).kind = ew::PICK_NONE;
    let nav_kind = |np: P| { (*hover).kind = ew::PICK_NAVPOINT; (*hover).object = np; };
    match kind {
        "navpoint" | "ambientnav" => {
            let Some(&np) = pick(&level_navs, a) else { return false };
            let p = rd::<ew::V3>(np, ew::NP_POS);
            let r = addr_of_mut!(script_editor_mouse_ray);
            (*r).origin = ew::V3 { x: p.x + (b % 9) as f32 * 0.5 - 2.0, y: p.y + 1.5, z: p.z + (b / 9 % 9) as f32 * 0.5 - 2.0 };
            (*r).dir = ew::V3 { x: 0.0, y: -1.0, z: 0.0 };
            es::script_editor_add_navpoint(if kind == "navpoint" { ew::NAV_LEVEL } else { ew::NAV_AMBIENT });
        }
        "creature" => {
            let (Some(&np), Some(c)) = (pick(&level_navs, a), pick(&d.chars, b)) else { return false };
            nav_kind(np);
            script_editor_new_selection = c.c.info;
            es::script_editor_place_creature();
        }
        "delnav" => {
            let Some(&np) = pick(if b % 2 == 0 && !ambient_navs.is_empty() { &ambient_navs } else { &level_navs }, a) else { return false };
            select(ew::PICK_NAVPOINT, np);
            es::script_editor_on_delete(PRESSED, id(g!(script_editor_delete_button)));
        }
        "delcreature" => {
            let Some(&c) = pick(&chars, a) else { return false };
            select(ew::PICK_CHARACTER, c);
            es::script_editor_on_delete(PRESSED, id(g!(script_editor_delete_button)));
        }
        "rename" => {
            let (nav, name) = (b % 2 == 0, format!("$u{:03}", b % 1000));
            let navs: Vec<P> = level_navs.iter().chain(&ambient_navs).copied().collect();
            let Some(&o) = pick(if nav { &navs } else { &chars }, a) else { return false };
            select(if nav { ew::PICK_NAVPOINT } else { ew::PICK_CHARACTER }, o);
            set_text(g!(script_editor_name_inputbox), &name);
            es::navpoint_set_name();
        }
        "move" => {
            // as handle_input drags one
            let navs: Vec<P> = level_navs.iter().chain(&ambient_navs).copied().collect();
            let Some(&np) = pick(&navs, a) else { return false };
            let old = rd::<[f32; 3]>(np, ew::NP_POS);
            let new = [old[0] + (b % 5) as f32 * 0.25 + 0.25, old[1], old[2]];
            let i = if rd::<i32>(np, ew::NP_TYPE) == 3 { ambient_find_at(old.as_ptr()) } else { -1 };
            if i >= 0 {
                wr(g!(level_ambients).wrapping_add(i as usize * ew::LA_SIZEOF), ew::LA_POS, new);
            }
            wr(np, ew::NP_POS, new);
        }
        // the height above the ground alone, which a file does not have: only the memory shows it
        "ground" => {
            let Some(&np) = pick(&level_navs, a) else { return false };
            wr(np, ew::NP_GROUND, rd::<f32>(np, ew::NP_GROUND) + (b % 7) as f32 * 0.25 + 0.25);
        }
        "turn" => {
            let Some(&np) = pick(&level_navs, a) else { return false };
            wr(np, ew::NP_HEADING, (b % 60) as f32 * 0.1);
        }
        "action" => {
            let Some(&c) = pick(&chars, a) else { return false };
            select(ew::PICK_CHARACTER, c);
            let insert = b % 3 == 0 && { let l = g!(script_editor_action_listbox); let ok = choose(l, b / 5); script_editor_cur_action = es::ui_listbox_get_selected(l.cast()).cast(); ok };
            let button = if insert { g!(script_editor_insert_action_button) } else { g!(script_editor_append_action_button) };
            es::script_editor_add_action_cb(PRESSED, id(button));
            choose(g!(script_editor_action_type_listbox), b / 7);
            es::script_editor_apply_action_params();
        }
        "delaction" | "actionup" | "param" | "text" | "actionnav" => {
            let with: Vec<P> = d.chars.iter().filter(|e| e.c.scripts[0].is_some() && matches!(e.c.ty, 4 | 5 | 9)).map(|e| eu::char_record(e.id)).collect();
            let Some(&c) = pick(&with, a) else { return false };
            select(ew::PICK_CHARACTER, c);
            let l = g!(script_editor_action_listbox);
            if !choose(l, b) {
                return false;
            }
            script_editor_cur_action = es::ui_listbox_get_selected(l.cast()).cast();
            let n = rd::<i32>(script_editor_cur_action, ew::ULE_DATA) as usize;
            let act = script_editor_cur_script.wrapping_add(ew::SO_ACTIONS + n * ew::SA_SIZEOF);
            match kind {
                "delaction" => { es::script_editor_delete_action_cb(PRESSED, id(g!(script_editor_delete_action_button))); }
                "actionup" if b % 2 == 0 => { es::script_editor_action_up_cb(PRESSED, id(g!(script_editor_action_up_button))); }
                "actionup" => { es::script_editor_action_down_cb(PRESSED, id(g!(script_editor_action_down_button))); }
                "param" => {
                    es::script_editor_edit_button_cb(PRESSED, 0);
                    if crate::ui_window::rs_ui_window_is_disabled(g!(script_editor_params_window).cast()) {
                        return false;
                    }
                    set_text(g!(script_editor_param_inputboxes), &format!("{}", b % 20));
                    es::script_editor_params_ok_cb(PRESSED, 0);
                }
                "text" => {
                    if rd::<u32>(act, 0x10) == 0 {
                        return false;
                    }
                    let t = CString::new("x".repeat(1 + b as usize % 60)).unwrap();
                    es::script_editor_store_string(act.cast(), t.as_ptr() as *mut c_char);
                }
                _ => {
                    let Some(&np) = pick(&level_navs, b / 3) else { return false };
                    if rd::<P>(act, ew::SA_NAV).is_null() {
                        return false;
                    }
                    wr(act, ew::SA_NAV, np);
                }
            }
        }
        "ambient" => {
            let Some(&np) = pick(&ambient_navs, a) else { return false };
            select(ew::PICK_NAVPOINT, np);
            es::script_editor_list_ambient_sounds(np.cast());
            if b % 3 != 0 && choose(g!(script_editor_ambient_listbox), b) {
                let e = es::ui_listbox_get_selected(g!(script_editor_ambient_listbox).cast()) as P;
                ib_set_text(g!(script_editor_ambient_name_inputbox), rd(e, 0x40));
            }
            set_text(g!(script_editor_ambient_volume_inputbox), &format!("0.{}", 1 + b % 9));
            es::script_editor_ambient_ok(PRESSED, id(g!(script_editor_ambient_ok_button)));
        }
        "door" => {
            let Some(door) = pick(&d.doors, a) else { return false };
            select(ew::PICK_DOOR, door.object as P);
            es::script_editor_list_door_sounds(door.object as *mut c_void);
            choose(g!(script_editor_door_open_sound_listbox), b);
            if b % 5 == 0 {
                es::ui_listbox_clear_selection(g!(script_editor_door_close_sound_listbox).cast());
            }
            cb_set_checked(g!(script_editor_door_locked_checkbox).cast(), b % 2 == 0);
            set_text(g!(script_editor_door_skill_inputbox), &format!("{}", b % 100));
            es::script_editor_door_ok(PRESSED, id(g!(script_editor_door_ok_button)));
        }
        "click" => {
            let objects = eu::level_objects();
            let Some(&l) = pick(&objects, a % 40) else { return false };
            select(ew::PICK_OBJECT, l);
            if !lc_entry_exists(l) {
                if d.clicks.len() >= 48 {
                    return false;
                }
                lc_entry_add(l);
            }
            es::script_editor_show_door_lock(l.cast());
            if b % 4 == 0 {
                es::script_editor_door_lock_remove_cb(PRESSED, id(g!(script_editor_door_lock_remove_button)));
            } else {
                set_text(g!(script_editor_door_lock_item_inputbox), &format!("Text {b}"));
                cb_set_checked(g!(script_editor_door_lock_give_checkbox).cast(), b % 3 == 0);
                set_text(g!(script_editor_door_lock_value_inputbox), &format!("{}", b % 500));
                es::script_editor_door_lock_ok_cb(PRESSED, id(g!(script_editor_door_lock_ok_button)));
            }
        }
        "creaturelevel" => {
            let Some(&c) = pick(&chars, a) else { return false };
            select(ew::PICK_CHARACTER, c);
            es::script_editor_show_creature_info(c.cast());
            let radios = [g!(script_editor_creature_friendly_radio), g!(script_editor_creature_neutral_radio), g!(script_editor_creature_hostile_radio), g!(script_editor_creature_evil_radio)];
            if b % 3 == 0 {
                for (k, r) in radios.into_iter().enumerate() {
                    cb_set_checked(r.cast(), k == (b / 3 % 4) as usize);
                }
            }
            set_text(g!(script_editor_creature_level_inputbox), &format!("{}", b % 30));
            es::script_editor_creature_ok(PRESSED, id(g!(script_editor_creature_ok_button)));
        }
        "item" => {
            let having: Vec<P> = level_navs.iter().copied().filter(|&np| rd::<i32>(np, ew::NP_LEVEL_ITEM) >= 0).collect();
            let old = b % 3 != 0 && !having.is_empty();
            let Some(&np) = pick(if old { &having } else { &level_navs }, a) else { return false };
            select(ew::PICK_NAVPOINT, np);
            es::script_editor_show_level_item(np.cast());
            choose(g!(script_editor_level_item_listbox), b / 3);
            set_text(g!(script_editor_level_item_count_inputbox), &format!("{}", if old && b % 2 == 0 { 0 } else { 1 + b % 3 }));
            es::script_editor_level_item_ok(PRESSED, id(g!(script_editor_level_item_ok_button)));
        }
        _ => return false,
    }
    let _ = selected();
    true
}
unsafe fn action(kind: &str, a: u32, b: u32) -> bool {
    let mut did = false;
    eu::as_action(|| did = act(kind, a, b));
    // what the next frame would do for the action's own selection (the next action selects something else before it)
    script_editor_lists_dirty = false;
    es::ui_button_set_latched(g!(script_editor_change_button).cast(), false);
    did
}

/// What a Save can write, without the history's ids: a navpoint is its table and number.
unsafe fn view(d: &Doc) -> Vec<String> {
    let nav = |id: u32| (0..2).find_map(|k| d.navs[k].iter().position(|n| n.id == id).map(|i| format!("{k}:{i}"))).unwrap_or_default();
    let mut v = Vec::new();
    for t in &d.navs {
        v.extend(t.iter().map(|n| format!("nav {:?}", crate::editor_history::Nav { id: 0, ..n.clone() })));
    }
    for e in &d.chars {
        let mut c = e.c.clone();
        let mut refs = nav(core::mem::take(&mut c.nav));
        for s in c.scripts.iter_mut().flatten() {
            for a in &mut s.actions {
                refs += &format!(" {}", nav(core::mem::take(&mut a.nav)));
                a.text.iter_mut().for_each(|t| t.0 = 0);
            }
        }
        v.push(format!("char {c:?} {refs}"));
    }
    v.extend(d.clicks.iter().filter(|c| c.object != 0).map(|c| format!("{c:?}")));
    v.extend(d.doors.iter().map(|c| format!("{c:?}")));
    v.extend(d.ambients.iter().map(|c| format!("{c:?}")));
    v.extend(d.items.iter().map(|i| format!("{:?} {}", Item { nav: 0, ..i.clone() }, nav(i.nav))));
    v.push(format!("lists {:?} dirty {} {}", d.lists, d.ambients_dirty, d.items_dirty));
    v
}
/// The same without what is marked as unsaved: the Saves between change that.
fn differs_but_marks(a: &[String], b: &[String]) -> Option<String> {
    let cut = |v: &[String]| v.iter().map(|l| if l.starts_with("lists ") { l.split(" dirty ").next().unwrap_or("").into() } else { l.clone() }).collect::<Vec<String>>();
    differs(&cut(a), &cut(b))
}
fn differs(a: &[String], b: &[String]) -> Option<String> {
    // an undo marks ambients and items as unsaved also after an action that changed them and left the editor's own mark alone (a deleted navpoint)
    let same = |a: Option<&String>, b: Option<&String>| a == b || matches!((a, b), (Some(a), Some(b)) if a.starts_with("lists ") && a.contains(" dirty ") && {
        let (x, y) = (a.rsplit_once(" dirty ").unwrap(), b.rsplit_once(" dirty ").unwrap());
        x.0 == y.0 && x.1.split(' ').zip(y.1.split(' ')).all(|(a, b)| a == "false" || b == "true")
    });
    if let Some(i) = (0..a.len().max(b.len())).find(|&i| !same(a.get(i), b.get(i))) {
        let s = |x: Option<&String>| x.map_or("(none)".into(), |x| x.chars().take(700).collect::<String>());
        return Some(format!("line {i}: was {} | is {}", s(a.get(i)), s(b.get(i))));
    }
    None
}

struct Rng(u32);
impl Rng {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        self.0 >> 4
    }
}
#[derive(Clone, Copy)]
enum Op {
    Do(usize, u32, u32),
    Undo(bool),
}
fn sequence(seed: u32, n: usize, percent: u32) -> Vec<Op> {
    let mut r = Rng(seed);
    (0..n).map(|_| if r.next() % 100 < percent { Op::Undo(r.next() % 5 < 2) } else { Op::Do(r.next() as usize % KINDS.len(), r.next(), r.next()) }).collect()
}
unsafe fn random(seed: u32, n: usize, percent: u32, out: &mut dyn FnMut(String)) {
    let mut states = Vec::from([view(&eu::doc())]);
    let (mut bad, mut done, mut undone, mut most) = (0, 0, 0, 0);
    let mut kinds = [0; KINDS.len()];
    for (i, op) in sequence(seed, n, percent).into_iter().enumerate() {
        let at = eu::steps().0;
        match op {
            Op::Do(k, a, b) => {
                action(KINDS[k], a, b);
                let now = eu::steps().0;
                if now > at {
                    done += 1;
                    kinds[k] += 1;
                    states.truncate(at + 1);
                    states.push(view(&eu::doc()));
                }
            }
            Op::Undo(redo) => {
                let label = eu::label(redo);
                eu::request(redo);
                let now = eu::steps().0;
                if now == at {
                    continue;
                }
                undone += 1;
                if let Some(t) = differs(&states[now], &view(&eu::doc())) {
                    bad += 1;
                    if bad < 6 {
                        out(format!("editor random: op {i} {} [{label}] differs: {t}", if redo { "redo" } else { "undo" }));
                    }
                }
            }
        }
        most = most.max(eu::bytes());
    }
    let by: Vec<String> = KINDS.iter().zip(kinds).map(|(k, n)| format!("{k} {n}")).collect();
    out(format!("editor random: seed {seed}, {done} actions, {undone} undone or redone, {bad} different, at most {most} bytes; {}", by.join(", ")));
}
/// The actions of the same sequence that its undos leave standing.
/// (An action that is refused is no step: only the game knows which, so the list comes from a run of `survivors`.)
unsafe fn replay(seed: u32, n: usize, percent: u32, out: &mut dyn FnMut(String)) {
    let list = core::mem::take(&mut *addr_of_mut!(SURVIVED));
    let ops = sequence(seed, n, percent);
    let mut did = 0;
    for i in list {
        if let Op::Do(k, a, b) = ops[i] {
            did += action(KINDS[k], a, b) as i32;
        }
    }
    out(format!("editor replay: {did} actions, {}", eu::report()));
}
static mut SURVIVED: Vec<usize> = Vec::new();
/// The numbers of the actions that are done at the end of the sequence.
unsafe fn survivors(seed: u32, n: usize, percent: u32, out: &mut dyn FnMut(String)) {
    let mut stack: Vec<usize> = Vec::new();
    let mut at = 0;
    for (i, op) in sequence(seed, n, percent).into_iter().enumerate() {
        match op {
            Op::Do(k, a, b) => {
                action(KINDS[k], a, b);
                if eu::steps().0 > at {
                    stack.truncate(at);
                    stack.push(i);
                }
            }
            Op::Undo(redo) => eu::request(redo),
        }
        at = eu::steps().0;
    }
    stack.truncate(at);
    out(format!("editor survivors: {}", stack.iter().map(|i| format!("{i}")).collect::<Vec<_>>().join(",")));
}

/// Size and hash of what the last Save's files hold now ("-": no such file).
unsafe fn files() -> String {
    use crate::editor_backup::Stamp;
    let level = core::ffi::CStr::from_ptr(g!(level_info) as *const c_char).to_string_lossy();
    let script = core::ffi::CStr::from_ptr(ib_get_text(g!(script_editor_save_filename_inputbox))).to_string_lossy();
    let v: Vec<String> = [(path_scripts, format!("{script}")), (path_tables_levels, format!("{level}.tbl")), (path_tables, "level_items.tbl".into())].iter().map(|(path, n)| {
        let name = CString::new(n.as_str()).unwrap_or_default();
        crate::editor_files::read_table(name.as_ptr(), *path).map(|t| Stamp::of(&t)).map_or(format!("{n} -"), |s| format!("{n} {}:{:016x}", s.size, s.hash))
    }).collect();
    v.join(" | ")
}
unsafe fn save(cutscene: bool) -> String {
    es::script_editor_save_button_cb(PRESSED, id(g!(script_editor_save_button)));
    cb_set_checked(g!(script_editor_save_level_radio).cast(), !cutscene);
    cb_set_checked(g!(script_editor_save_cutscene_radio).cast(), cutscene);
    es::script_editor_show_script_dialog();
    es::script_editor_save_ok_cb(PRESSED, id(g!(script_editor_save_ok_button)));
    files()
}
/// Each kind of action alone: Save, do, Save, undo, Save (as the first), redo, Save (as the second), undo.
unsafe fn kinds(seed: u32, only: Option<&str>, out: &mut dyn FnMut(String)) {
    let mut r = Rng(seed);
    let (mut bad, mut good) = (0, 0);
    let first = save(false);
    for k in KINDS.iter().filter(|k| only.is_none_or(|o| o == **k)) {
        let mut tries = 0;
        let at = eu::steps().0;
        let was = view(&eu::doc());
        while eu::steps().0 == at && tries < 60 {
            action(k, r.next(), r.next());
            tries += 1;
        }
        if eu::steps().0 == at {
            out(format!("editor kinds: {k}: nothing to do it on"));
            continue;
        }
        let label = eu::label(false);
        let is = view(&eu::doc());
        let done = save(false);
        eu::request(false);
        let undone = save(false);
        let mut memory = differs_but_marks(&was, &view(&eu::doc())).map(|t| format!("undo: {t}"));
        eu::request(true);
        let redone = save(false);
        memory = memory.or(differs_but_marks(&is, &view(&eu::doc())).map(|t| format!("redo: {t}")));
        eu::request(false);
        if let Some(t) = &memory {
            out(format!("editor kinds: {k}: WRONG in memory, {t}"));
        }
        let ok = memory.is_none() && undone == first && redone == done && (done != first || *k == "ground");
        if ok { good += 1 } else { bad += 1 }
        out(format!("editor kinds: {k} [{label}]: {}", if ok { "ok".into() } else { format!("WRONG: first {first} // done {done} // undone {undone} // redone {redone}") }));
    }
    let last = save(false);
    out(format!("editor kinds: {good} good, {bad} wrong; at the end {}", if last == first { "as at first" } else { "WRONG, not as at first" }));
}

/// One `editor ...` line, on the game thread.
pub unsafe fn run(line: &str, out: &mut dyn FnMut(String)) {
    let w: Vec<&str> = line.split_whitespace().collect();
    let num = |i: usize, d: u32| w.get(i).and_then(|s| s.parse().ok()).unwrap_or(d);
    if game_flags & 0x80 == 0 {
        return out("editor: not open".into());
    }
    if !eu::on() {
        return out("editor: extras off".into());
    }
    match w.first().copied().unwrap_or("status") {
        "status" => out(eu::report()),
        "undo" => { eu::request(false); out(eu::report()) }
        "redo" => { eu::request(true); out(eu::report()) }
        "all" => {
            let redo = w.get(1) == Some(&"redo");
            loop {
                let at = eu::steps().0;
                eu::request(redo);
                if eu::steps().0 == at {
                    break;
                }
            }
            out(eu::report())
        }
        "do" => {
            let did = action(w.get(1).copied().unwrap_or(""), num(2, 0), num(3, 0));
            out(format!("editor do: {} {}", if did { "done" } else { "nothing to do it on" }, eu::report()))
        }
        "random" => { random(num(1, 1), num(2, 100) as usize, num(3, 35), out); out(eu::report()) }
        "survivors" => { survivors(num(1, 1), num(2, 100) as usize, num(3, 35), out); out(eu::report()) }
        "survived" => (*addr_of_mut!(SURVIVED)).extend(w[1..].iter().flat_map(|s| s.split(',')).filter_map(|s| s.parse::<usize>().ok())),
        "replay" => replay(num(1, 1), num(2, 100) as usize, num(3, 35), out),
        "save" => {
            let f = save(w.get(1) == Some(&"cutscene"));
            out(format!("editor save: {f}; {}", eu::report()))
        }
        "place" => out(crate::editor_place::command(&w[1..])),
        "steps" => out(format!("editor steps: {}", eu::labels().join(" / "))),
        "files" => out(format!("editor files: {}", files())),
        "kinds" => kinds(num(1, 1), w.get(2).copied(), out),
        "levels" => {
            let v = crate::editor_levels::entries();
            let from = num(1, 0) as usize;
            for e in v.iter().skip(from).take(num(2, 200) as usize) {
                out(format!("editor level: {} | {} | {}", e.level, e.script, e.row));
            }
        }
        "open" => match crate::editor_levels::entries().iter().find(|e| w.get(1).is_some_and(|s| s.eq_ignore_ascii_case(&e.script))) {
            Some(e) => {
                crate::editor_levels::open(e, w.get(2) != Some(&"yes"));
                out(format!("editor open: {}", e.row));
            }
            None => out("editor open: no such level".into()),
        },
        "size" => {
            let t = super::battle::now();
            let d = eu::doc();
            let us = super::battle::ms(super::battle::now() - t) * 1000.0;
            let acts: usize = d.chars.iter().flat_map(|e| e.c.scripts.iter().flatten()).map(|s| s.actions.len()).sum();
            out(format!("editor size: snapshot {us:.0} us: {} + {} navpoints, {} characters, {acts} actions, {} click objects, {} doors, {} ambients, {} items; {}",
                        d.navs[0].len(), d.navs[1].len(), d.chars.len(), d.clicks.len(), d.doors.len(), d.ambients.len(), d.items.len(), eu::report()))
        }
        x => out(format!("editor: unknown {x}")),
    }
}
