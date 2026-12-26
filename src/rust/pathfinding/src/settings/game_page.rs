//! The settings pages drawn by the game (round 19, src/rust/notes/r19-pages.md): F10, F2 and both Options buttons open them over whatever screen
//! is there; a running game pauses. The pages take every key and click. Values are edited in game_page_model.rs and drawn by game_page_draw.rs;
//! this file opens and closes, reads the input, and saves.
//!
//! Input: the window's own messages (`message`), not the game's key queue, because the pages must see the key itself, before [KeyBindings] turn it into
//! another, and typed characters. While the pages are closed the game asks `is_open` a few times a frame and nothing else.
//!
//! Save writes summonerfix.ini first (only what changed), then summoner.cfg the way the Options screen does. Display settings that could leave the
//! player without a picture are asked about: used at once through live.rs and written after Yes, or written with [Pending] (pending.rs) and asked
//! about after the restart.
use super::game_page_draw as pic;
use super::game_page_layout::Layout;
use super::game_page_model::{dotted, plan, tried_at_once, typed, values, Change, Model, Row, Start, PAGES};
use super::ini::{atof, atoi, save_changed, Ini};
use super::keys::COMMAND_ROOM;
use super::table::{self as t, cfg_put, cfg_text, Kind, Page, Setting, When, CFG_SIZE};
use super::{live, pending, win};
use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use windows_sys::Win32::System::SystemInformation::GetTickCount64;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

extern "C" {
    static exp_mouse_raw_x: i32;
    static exp_mouse_raw_y: i32;
    static mut ui_tooltip_visible: bool;
    static game_flags: i32;
    static interface_cur_screen: i32;
    static mut Summoner_options: [u8; CFG_SIZE];
    #[link_name = "rs_input_os_mouse_is_down"] fn mouse_is_down(b: i32) -> bool;
    #[link_name = "rs_input_os_mouse_was_pressed"] fn mouse_was_pressed(b: i32) -> bool;
    #[link_name = "rs_input_os_mouse_get_delta"] fn mouse_get_delta(dx: *mut i32, dy: *mut i32, dz: *mut i32);
    #[link_name = "rs_input_os_mouse_flush"] fn mouse_flush();
    #[link_name = "rs_input_os_key_flush"] fn key_flush();
    #[link_name = "rs_game_sound_game_play_sound"] fn game_play_sound(handle: i32, volume: f32, pan: f32, unused: i32, group: i32) -> i32;
    #[link_name = "_Z20snd_set_group_volumeif"] fn snd_set_group_volume(group: i32, volume: f32);
    #[link_name = "rs_game_sound_music_set_volume"] fn music_set_volume(volume: f32);
    #[link_name = "rs_gr2d_set_gamma"] fn gr_set_gamma(gamma: f32);
    #[link_name = "_Z18snd_is_eax_enabledv"] fn snd_is_eax_enabled() -> bool;
    #[link_name = "_Z18eax_restore_reverbv"] fn eax_restore_reverb();
    #[link_name = "_Z15eax_mute_reverbv"] fn eax_mute_reverb();
    #[link_name = "rs_level_load_game_pause"] fn game_pause(a: i32, b: i32);
    #[link_name = "rs_level_load_game_unpause"] fn game_unpause();
    #[link_name = "rs_level_load_game_is_paused"] fn game_is_paused() -> bool;
    #[link_name = "rs_main_loop_summoner_cfg_save"] fn summoner_cfg_save();
    #[link_name = "rs_render_scene_options_apply_detail"] fn options_apply_detail();
    #[link_name = "rs_game_misc_gameseq_get_state"] fn gameseq_get_state() -> i32;
    #[link_name = "rs_game_misc_gameseq_set_state"] fn gameseq_set_state(state: i32);
    #[link_name = "rs_ui_core_ui_message_box_is_active"] fn message_box_is_active() -> bool;
    #[link_name = "rs_ui_core_interface_set_screen"] fn interface_set_screen(id: i32, arg: *mut core::ffi::c_void);
}

const STATE_QUIT: i32 = 3;
const STATE_PLAY: i32 = 4;
const SCREEN_OPTIONS: i32 = 12;
const SCREEN_DIALOGUE: i32 = 13;
const SCREEN_MAIN_MENU: i32 = 14;
/// game_flags: a cutscene, the script editor; a conversation, no input, the party is dead.
const GF_NEVER: i32 = 0x20 | 0x80;
const GF_NOT_FROM_PLAY: i32 = 0x100 | 0x10000 | 0x40000;

const SOUND_YES: i32 = 0x23;
const SOUND_NO: i32 = 0x24;
const SOUND_CLICK: i32 = 0x28;

/// How long "Keep these settings?" waits, in real time.
const ASK_MS: u64 = 15_000;

/// The keys of the pages (scan codes, 0x80 added for the extended ones).
mod key {
    pub const ESC: i32 = 0x01;
    pub const BACKSPACE: i32 = 0x0e;
    pub const TAB: i32 = 0x0f;
    pub const ENTER: i32 = 0x1c;
    pub const ENTER_PAD: i32 = 0x9c;
    pub const SPACE: i32 = 0x39;
    pub const SHIFT: [i32; 2] = [0x2a, 0x36];
    pub const HOME: i32 = 0xc7;
    pub const UP: i32 = 0xc8;
    pub const PAGE_UP: i32 = 0xc9;
    pub const LEFT: i32 = 0xcb;
    pub const RIGHT: i32 = 0xcd;
    pub const END: i32 = 0xcf;
    pub const DOWN: i32 = 0xd0;
    pub const PAGE_DOWN: i32 = 0xd1;
    pub const DELETE: i32 = 0xd3;
}

// ---- What is on the screen ---------------------------------------------------------------------------------------------------------------------

/// What the next keys are for.
enum Mode {
    Pages,
    /// The next key or mouse button is the row's; with a command: a new console key.
    Key(Option<Vec<u8>>),
    /// A field being typed in. `fresh`: the first character replaces the old text.
    Text { text: Vec<u8>, fresh: bool },
}

enum Question {
    /// Used already, written after Yes. True: the game must restart for other settings.
    KeepLive(Vec<Change>, Vec<Change>, bool),
    /// After a restart: [Pending].
    KeepStarted,
    Restart,
    Say,
}

pub struct Ask {
    what: Question,
    text: String,
    pub buttons: &'static [&'static str],
    pub focus: usize,
    /// GetTickCount64 of the answer "no"; 0: waits.
    until: u64,
}

impl Ask {
    pub fn text(&self) -> String {
        if self.until == 0 {
            return self.text.clone();
        }
        let left = self.until.saturating_sub(unsafe { GetTickCount64() }).div_ceil(1000);
        format!("{} The old ones come back in {left} seconds.", self.text)
    }
}

pub struct State {
    ini: Ini,
    pub model: Option<Model>,
    pub page: usize,
    /// Per page: the selected row (the three buttons follow the rows), and the first row shown.
    pub selected: [usize; PAGES.len()],
    pub first: [usize; PAGES.len()],
    mode: Mode,
    drag: bool,
    /// What the last action did, or why it did not (true); shown until another row is selected.
    said: Option<(String, bool)>,
    pub ask: Option<Ask>,
    /// The pages paused the game.
    paused: bool,
    /// What the running game uses: the ini when the pages were first opened, and what live.rs applied since.
    running: Vec<(&'static Setting, Vec<u8>)>,
}

static mut STATE: State = State {
    ini: Ini::new(), model: None, page: 0, selected: [0; PAGES.len()], first: [0; PAGES.len()], mode: Mode::Pages, drag: false, said: None, ask: None, paused: false, running: Vec::new(),
};

unsafe fn st() -> &'static mut State {
    &mut *(&raw mut STATE)
}

/// Something of this file is on the screen. Read by the hotkey thread too.
static OPEN: AtomicBool = AtomicBool::new(false);
/// F10 (host_keys.rs, its own thread).
static REQUEST: AtomicBool = AtomicBool::new(false);
/// The question of the last restart still has to be asked.
static ASK_AT_START: AtomicBool = AtomicBool::new(false);
/// When the pages were opened or closed (GetTickCount64): one press of F10 reaches the game twice, from the hotkey thread and as a message.
static SWITCHED: AtomicU64 = AtomicU64::new(0);

#[inline(always)]
pub fn is_open() -> bool {
    OPEN.load(Relaxed)
}

/// The pages fill the screen (a question over the main menu does not).
#[inline(always)]
pub fn covers() -> bool {
    is_open() && unsafe { (*(&raw const STATE)).model.is_some() }
}

unsafe fn just_switched() -> bool {
    GetTickCount64().wrapping_sub(SWITCHED.load(Relaxed)) < 300
}

pub fn log(s: &str) {
    let t = super::ini::z(format!("settings: {s}").as_bytes());
    unsafe { crate::host_keys::sys::klog!("%s", t.as_ptr() as *const core::ffi::c_char) };
}

unsafe fn sound(handle: i32) {
    game_play_sound(handle, 1.0, 0.0, 0, 0);
}

// ---- Opening and closing -----------------------------------------------------------------------------------------------------------------------

/// The hotkey thread: the settings key was pressed. While the pages are open they see the key themselves.
pub fn request() {
    if !is_open() && !unsafe { just_switched() } {
        REQUEST.store(true, Relaxed);
    }
}

/// Agent mode's `configkey`: the same without the clock, so that a scenario plays the same at any speed.
pub fn request_by_agent() {
    REQUEST.store(!is_open(), Relaxed);
}

/// The settings key opens the pages in the main menu and in play; not in a cutscene, a conversation, the script editor or under a message box.
unsafe fn may_open_by_key() -> bool {
    let play = gameseq_get_state() == STATE_PLAY;
    (play || interface_cur_screen == SCREEN_MAIN_MENU) && game_flags & GF_NEVER == 0 && !(play && game_flags & GF_NOT_FROM_PLAY != 0)
        && ![SCREEN_DIALOGUE, SCREEN_OPTIONS].contains(&interface_cur_screen) && !message_box_is_active()
}

/// interface_set_screen(12), the way of F2 and both Options buttons: true when the pages took it. `[Debug] OldOptions=1` keeps the game's own screen,
/// which scenarios of the old one use; so does the agent command `oldoptions`, once.
pub unsafe fn instead_of_options() -> bool {
    static OLD: super::ini::Key = super::ini::Key { section: c"Debug", name: c"OldOptions" };
    set_path(&st().ini);
    if OLD_ONCE || st().ini.int(&OLD, 0) != 0 {
        OLD_ONCE = false;
        return false;
    }
    open();
    true
}
static mut OLD_ONCE: bool = false;

/// The agent: the game's own Options screen.
pub unsafe fn old_options() {
    OLD_ONCE = true;
    interface_set_screen(SCREEN_OPTIONS, core::ptr::null_mut());
}

fn set_path(ini: &Ini) {
    ini.set_path(&[&super::folder()[..], b"summonerfix.ini"].concat());
}

unsafe fn read(ini: &Ini, s: &'static Setting) -> Vec<u8> {
    if s.is_ini() {
        ini.str(s.key(), s.def, COMMAND_ROOM)
    } else {
        cfg_text(s, &*(&raw const Summoner_options)).unwrap_or_default()
    }
}

/// Game thread.
pub unsafe fn open() {
    if is_open() || game_flags & GF_NEVER != 0 {
        return;
    }
    let st = st();
    set_path(&st.ini);
    let modes: Vec<_> = (0..).map_while(win::display_mode).collect();
    let ini = &st.ini;
    st.model = Some(Model::new(&|s| unsafe { read(ini, s) }, &modes, win::desktop_size(), &ini.section(c"KeyBindings"), &ini.section(c"ConsoleKeys")));
    if st.running.is_empty() {
        st.running = t::all().filter(|s| s.is_ini()).map(|s| (s, read(&st.ini, s))).collect();
    }
    (st.mode, st.drag, st.said, st.ask) = (Mode::Pages, false, None, None);
    for p in 0..PAGES.len() {
        (st.selected[p], st.first[p]) = (0, 0);
        st.skip_heads(p, 1);
    }
    if gameseq_get_state() == STATE_PLAY && game_flags & 1 != 0 && !game_is_paused() {
        game_pause(0, 0);
        st.paused = true;
    }
    shown(true);
}

unsafe fn shown(on: bool) {
    QUEUE.clear();
    if !on {
        key_flush(); // what was pressed here is not for the screen below
        mouse_flush();
    }
    SHIFT = false;
    SWITCHED.store(GetTickCount64(), Relaxed);
    OPEN.store(on, Relaxed);
}

unsafe fn close() {
    let st = st();
    (st.model, st.ask, st.mode) = (None, None, Mode::Pages);
    if core::mem::take(&mut st.paused) && gameseq_get_state() == STATE_PLAY {
        game_unpause();
    }
    shown(false);
}

/// Esc, Cancel: what was tried at once goes back.
unsafe fn cancel() {
    if let Some(m) = &st().model {
        for c in m.cfg_changes().iter().filter(|c| tried_at_once(c.set)) {
            try_now(c.set, &c.old);
        }
    }
    sound(SOUND_NO);
    close();
}

/// The volumes and the brightness follow the slider.
unsafe fn try_now(s: &Setting, v: &[u8]) {
    let v = atof(v) as f32;
    if core::ptr::eq(s, &t::SFX_VOLUME) {
        snd_set_group_volume(0, v);
    } else if core::ptr::eq(s, &t::MUSIC_VOLUME) {
        music_set_volume(v);
    } else if core::ptr::eq(s, &t::GAMMA) {
        gr_set_gamma(v);
    }
}

/// Before the game reads its settings (game/src/main.rs): a question that waits, or the old values back in the file.
pub unsafe fn at_start() {
    let st = st();
    set_path(&st.ini);
    // A second copy ends at once (os_init): it must not count as a try.
    if pending::waiting(&st.ini) && !super::game_runs(&st.ini) {
        ASK_AT_START.store(pending::start(&st.ini), Relaxed);
    }
}

// ---- Input -------------------------------------------------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
enum Ev {
    /// A key by its scan code; true: held, repeating.
    Key(i32, bool),
    Char(u8),
    Button(i32),
}
static mut QUEUE: Vec<Ev> = Vec::new();
static mut SHIFT: bool = false;

/// host_keys.rs keys_msg_handler, on the game's thread. True: the message was for the pages.
pub unsafe fn message(msg: u32, wp: usize, lp: isize) -> bool {
    if !is_open() {
        return false;
    }
    let scan = (lp >> 16) as i32 & 0xff | if lp & 0x0100_0000 != 0 { 0x80 } else { 0 };
    let e = match msg {
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            SHIFT |= key::SHIFT.contains(&scan);
            Ev::Key(scan, lp & 0x4000_0000 != 0)
        }
        WM_KEYUP | WM_SYSKEYUP => {
            if key::SHIFT.contains(&scan) {
                SHIFT = false;
            }
            return false; // a mouse button that a key held down is let go
        }
        WM_CHAR if (0x20..0x7f).contains(&wp) => Ev::Char(wp as u8),
        WM_LBUTTONDOWN => Ev::Button(0),
        WM_RBUTTONDOWN => Ev::Button(1),
        WM_MBUTTONDOWN => Ev::Button(2),
        WM_XBUTTONDOWN => Ev::Button(if wp >> 16 & 0xffff == 1 { 3 } else { 4 }),
        _ => return false,
    };
    let q = &mut *(&raw mut QUEUE);
    if q.len() < 64 {
        q.push(e);
    }
    !matches!(e, Ev::Button(0..=2)) // the game counts those three itself
}

/// Every frame, before the interface's own input. True: the pages (or a question) took the frame.
pub unsafe fn frame() -> bool {
    if !is_open() {
        if REQUEST.swap(false, Relaxed) && may_open_by_key() {
            open();
        } else if ASK_AT_START.load(Relaxed) && interface_cur_screen == SCREEN_MAIN_MENU && !message_box_is_active() {
            ASK_AT_START.store(false, Relaxed);
            let text = "The new display settings are in use. Do you want to keep them?";
            st().ask = Some(Ask { what: Question::KeepStarted, text: text.into(), buttons: KEEP, focus: 1, until: GetTickCount64() + ASK_MS });
            shown(true);
        }
        return is_open();
    }
    ui_tooltip_visible = false; // one of the HUD would be drawn over the page
    if game_flags & GF_NEVER != 0 || !(gameseq_get_state() == STATE_PLAY || interface_cur_screen == SCREEN_MAIN_MENU) {
        cancel(); // the game went somewhere else
        return is_open();
    }
    let st = st();
    let (s, mouse) = (pic::screen(!covers()), (exp_mouse_raw_x, exp_mouse_raw_y));
    let l = pic::layout(&s);
    let events = core::mem::take(&mut *(&raw mut QUEUE));
    let mut pressed = mouse_was_pressed(0);
    for e in events {
        if !is_open() {
            break;
        }
        if let Ev::Button(_) = e {
            // a mouse button for a binding is not also a click
            if matches!(st.mode, Mode::Key(_)) && st.ask.is_none() {
                pressed = false;
                st.event(e, &l);
            }
        } else if st.ask.is_some() {
            st.ask_event(e);
        } else {
            st.event(e, &l);
        }
    }
    if !is_open() {
        return true;
    }
    if st.ask.is_some() {
        st.ask_frame(&s, &l, mouse, pressed);
    } else {
        st.mouse_frame(&l, mouse, pressed);
    }
    true
}

pub unsafe fn draw() {
    pic::draw(st(), !covers(), (exp_mouse_raw_x, exp_mouse_raw_y));
}

const KEEP: &[&str] = &["Keep them", "Old settings"];
const SAVE: usize = 0;
const DEFAULTS: usize = 1;

impl State {
    fn rows(&self) -> Vec<Row> {
        self.model.as_ref().map_or_else(Vec::new, |m| m.rows(self.page))
    }
    /// The selected row, None when it is a button.
    fn row(&self) -> Option<Row> {
        self.rows().get(self.selected[self.page]).copied()
    }

    /// A heading cannot be selected: goes on in the direction `by`.
    fn skip_heads(&mut self, page: usize, by: i32) {
        let Some(m) = &self.model else { return };
        let rows = m.rows(page);
        let n = rows.len() + 3;
        while rows.get(self.selected[page]).is_some_and(|r| !r.can_select()) {
            self.selected[page] = (self.selected[page] as i32 + by).rem_euclid(n as i32) as usize;
        }
    }

    fn select(&mut self, i: usize) {
        self.selected[self.page] = i;
        self.said = None;
    }

    /// Up and down, through the buttons and round the end.
    fn walk(&mut self, by: i32) {
        let n = self.rows().len();
        let at = self.selected[self.page];
        // the three buttons are one step
        let next = if at >= n { if by > 0 { 0 } else { n - 1 } } else { (at as i32 + by).rem_euclid(n as i32 + 1) as usize };
        self.select(next);
        self.skip_heads(self.page, by);
    }

    fn jump(&mut self, by: i32) {
        let n = self.rows().len();
        self.select((self.selected[self.page].min(n - 1) as i32 + by).clamp(0, n as i32 - 1) as usize);
        self.skip_heads(self.page, if by > 0 { 1 } else { -1 });
        if self.selected[self.page] >= n {
            self.select(0); // from the heading at the top
            self.skip_heads(self.page, 1);
        }
    }

    fn turn_to(&mut self, page: usize) {
        (self.page, self.said) = (page, None);
    }

    /// What the field of row `i` shows while it waits for a key or is typed in.
    pub fn entry(&self, i: usize) -> Option<String> {
        if i != self.selected[self.page] {
            return None;
        }
        match &self.mode {
            Mode::Pages => None,
            Mode::Key(_) => Some("Press a key...".into()),
            Mode::Text { text, .. } => Some(format!("{}_", super::game_page_model::lossy(text))),
        }
    }

    /// The help line, the line under it, and whether the first is a warning.
    pub fn help(&self) -> (String, String, bool) {
        let (Some(m), Some(r)) = (&self.model, self.row()) else {
            let i = self.selected[self.page].saturating_sub(self.rows().len());
            let t = ["Writes the changes of all pages.", "Sets this page back to the standard values. Save writes them.", "Leaves without saving."][i.min(2)];
            return self.said.clone().map_or((t.into(), String::new(), false), |s| (s.0, String::new(), s.1));
        };
        let keys = match self.mode {
            Mode::Key(_) if matches!(r, Row::Action(_)) => "The key or mouse button you press does this from now on. Esc: no change.",
            Mode::Key(_) => "Esc: no change.",
            Mode::Text { .. } => "Enter: take it. Esc: no change.",
            Mode::Pages => "",
        };
        let said = self.said.clone().or_else(|| m.conflict(r).map(|c| (c, true)));
        let (text, bad) = said.unwrap_or_else(|| (m.help(r), false));
        (text, if keys.is_empty() { self.when(r).into() } else { keys.into() }, bad)
    }

    fn when(&self, r: Row) -> &'static str {
        match r {
            Row::Set(s) if tried_at_once(s) => "Applies at once. Cancel puts it back.",
            Row::Set(s) if s.is_ini() && unsafe { live::can_apply(&dotted(s)) } => {
                let shown = self.model.as_ref().map_or(String::new(), |m| super::game_page_model::lossy(m.get(s)));
                if [&t::RENDER_SCALE, &t::FSR_SHARPNESS].iter().any(|o| core::ptr::eq(*o, s)) && !crate::host_display::display::live_vulkan() {
                    "Does nothing now: only Vulkan uses it, and OpenGL is running."
                } else if !unsafe { live::can_apply_value(&dotted(s), &shown) } {
                    "Needs a restart of the game."
                } else if super::game_page_model::risky(s) {
                    "Applies when you save. Then you are asked to keep it."
                } else {
                    "Applies when you save."
                }
            }
            Row::Set(s) if s.when == When::Now && !super::game_page_model::risky(s) => "Applies when you save.",
            Row::Set(_) => "Needs a restart of the game.",
            _ => "Applies when you save.",
        }
    }

    unsafe fn change(&mut self, r: Row, by: i32) {
        let Some(m) = &mut self.model else { return };
        m.change(r, by);
        self.said = None;
        if let Row::Set(s) = r {
            if tried_at_once(s) {
                try_now(s, m.get(s));
            }
        }
    }

    unsafe fn start(&mut self, r: Row) {
        let Some(m) = &mut self.model else { return };
        self.said = None;
        sound(SOUND_CLICK);
        match m.start(r) {
            Start::Done => {}
            Start::Key => self.mode = Mode::Key(None),
            Start::Text => {
                let text = if let Row::Set(s) = r { m.get(s).to_vec() } else { Vec::new() };
                self.mode = Mode::Text { text, fresh: true };
            }
            Start::ResetKeys => {
                m.reset_keys();
                self.said = Some(("All keys are the standard ones again. Save writes that.".into(), false));
            }
        }
    }

    unsafe fn event(&mut self, e: Ev, l: &Layout) {
        match (core::mem::replace(&mut self.mode, Mode::Pages), e) {
            (Mode::Key(_), Ev::Key(key::ESC, _)) => sound(SOUND_NO),
            (Mode::Key(command), Ev::Key(scan, false)) if scan != 0 => self.assign(command, scan),
            (Mode::Key(command), Ev::Button(b)) => self.assign(command, crate::host_keys::keynames::KEY_MOUSE_BASE + b),
            (Mode::Text { text, fresh }, e) => self.text_event(text, fresh, e),
            (Mode::Pages, Ev::Key(k, held)) => self.key(k, held, l),
            (Mode::Pages, Ev::Char(c)) => {
                // a digit begins a new number
                if let Some(Row::Set(s)) = self.row().filter(|_| c.is_ascii_digit()) {
                    if typed(s) {
                        self.mode = Mode::Text { text: vec![c], fresh: false };
                    }
                }
            }
            (m, _) => self.mode = m,
        }
    }

    unsafe fn assign(&mut self, command: Option<Vec<u8>>, code: i32) {
        let (Some(r), Some(m)) = (self.row(), &mut self.model) else { return };
        let said = match command {
            Some(c) => m.add_console(&c, code),
            None => m.assign(r, code),
        };
        sound(if said.is_ok() { SOUND_YES } else { SOUND_NO });
        let bad = said.is_err() || m.conflict(r).is_some();
        self.said = Some((said.unwrap_or_else(|e| e), bad));
        // a new command came before the row that adds one; a taken key may have removed one
        let n = self.rows().len();
        if command_row(r) {
            self.selected[self.page] = self.rows().iter().position(|r| matches!(r, Row::NewConsole)).unwrap_or(n - 1).min(self.selected[self.page]);
        }
    }

    unsafe fn text_event(&mut self, mut text: Vec<u8>, mut fresh: bool, e: Ev) {
        let command = matches!(self.row(), Some(Row::NewConsole));
        match e {
            Ev::Key(key::ESC, _) => return sound(SOUND_NO),
            Ev::Key(key::ENTER | key::ENTER_PAD, _) => return self.take_text(text),
            Ev::Key(key::BACKSPACE, _) => drop(text.pop()),
            Ev::Key(key::DELETE, _) => text.clear(),
            Ev::Char(c) => {
                if core::mem::take(&mut fresh) {
                    text.clear();
                }
                if text.len() < if command { COMMAND_ROOM - 1 } else { 10 } {
                    text.push(c);
                }
            }
            _ => {}
        }
        fresh &= matches!(e, Ev::Key(k, _) if k != key::BACKSPACE && k != key::DELETE);
        self.mode = Mode::Text { text, fresh };
    }

    unsafe fn take_text(&mut self, text: Vec<u8>) {
        let (Some(r), Some(m)) = (self.row(), &mut self.model) else { return };
        if let Row::Set(s) = r {
            match m.type_in(s, &text) {
                Ok(()) => sound(SOUND_YES),
                Err(e) => {
                    sound(SOUND_NO);
                    self.said = Some((e, true));
                    self.mode = Mode::Text { text, fresh: true };
                }
            }
        } else if !text.trim_ascii().is_empty() {
            self.mode = Mode::Key(Some(text.trim_ascii().to_vec()));
        }
    }

    unsafe fn key(&mut self, k: i32, held: bool, l: &Layout) {
        let n = self.rows().len();
        let at = self.selected[self.page];
        let settings_key = self.model.as_ref().map_or(-1, |m| super::keys::key_code(m.was(&t::CONFIG_KEY)));
        match k {
            key::ESC if !held => cancel(),
            key::UP => self.walk(-1),
            key::DOWN => self.walk(1),
            key::PAGE_UP => self.jump(-(l.rows as i32 - 1)),
            key::PAGE_DOWN => self.jump(l.rows as i32 - 1),
            key::HOME => self.jump(-(n as i32)),
            key::END => self.jump(n as i32),
            key::TAB => self.turn_to((self.page + if SHIFT { PAGES.len() - 1 } else { 1 }) % PAGES.len()),
            key::LEFT | key::RIGHT => {
                let by = if k == key::RIGHT { 1 } else { -1 };
                match self.row() {
                    Some(r) => self.change(r, by),
                    None => self.select(n + (at - n + 3 + by as usize % 3) % 3),
                }
            }
            key::ENTER | key::ENTER_PAD | key::SPACE if !held => match self.row() {
                Some(r) => self.start(r),
                None => self.press(at - n),
            },
            key::DELETE if !held => {
                if let (Some(r), Some(m)) = (self.row(), &mut self.model) {
                    let said = m.clear(r);
                    if let Row::Set(s) = r {
                        if tried_at_once(s) {
                            try_now(s, m.get(s));
                        }
                    }
                    self.skip_heads(self.page, 1);
                    self.said = Some((said, false)).filter(|s| !s.0.is_empty());
                }
            }
            _ if k == settings_key && !held && !just_switched() => cancel(),
            _ => {}
        }
    }

    unsafe fn press(&mut self, button: usize) {
        match button {
            SAVE => self.save(),
            DEFAULTS => {
                sound(SOUND_CLICK);
                if let Some(m) = &mut self.model {
                    m.defaults(self.page);
                    for s in [&t::SFX_VOLUME, &t::MUSIC_VOLUME, &t::GAMMA] {
                        try_now(s, m.get(s));
                    }
                }
                self.said = Some(("This page shows the standard values now. Save writes them.".into(), false));
            }
            _ => cancel(),
        }
    }

    unsafe fn mouse_frame(&mut self, l: &Layout, (x, y): (i32, i32), mut pressed: bool) {
        let (mut dx, mut dy, mut dz) = (0, 0, 0);
        mouse_get_delta(&mut dx, &mut dy, &mut dz);
        if pressed && !matches!(self.mode, Mode::Pages) {
            // a click ends a field as Enter does, and the wait for a key without one
            pressed = false;
            if let Mode::Text { text, .. } = core::mem::replace(&mut self.mode, Mode::Pages) {
                if !matches!(self.row(), Some(Row::NewConsole)) {
                    self.take_text(text);
                }
            }
        }
        if !matches!(self.mode, Mode::Pages) {
            return self.scroll(l, 0);
        }
        if !mouse_is_down(0) {
            self.drag = false;
        }
        let n = self.rows().len();
        if pressed {
            if let Some(p) = l.tabs.iter().position(|t| t.has(x, y)) {
                sound(SOUND_CLICK);
                self.turn_to(p);
                return self.scroll(l, 0);
            }
            if let Some(b) = l.buttons.iter().position(|b| b.has(x, y)) {
                return self.press(b);
            }
            let first = self.first[self.page];
            let hit = (0..l.rows.min(n - first)).find(|&i| l.row(i).has(x, y));
            if let Some((i, r)) = hit.map(|i| (i, self.rows()[first + i])).filter(|r| r.1.can_select()) {
                self.select(first + i);
                let (c, b) = (l.control(i), l.bar(i));
                match r {
                    _ if !c.has(x, y) => {}
                    Row::Set(s) if super::game_page_model::range(s).is_some() => {
                        self.drag = x < b.x + b.w + l.fh / 4;
                        if !self.drag && typed(s) {
                            self.start(r);
                        }
                    }
                    // the left half of a list goes back
                    Row::Set(s) if !matches!(s.kind, Kind::Switch | Kind::KeyName | Kind::Input) => {
                        self.change(r, if x < c.x + c.w / 2 { -1 } else { 1 });
                        sound(SOUND_CLICK);
                    }
                    _ => self.start(r),
                }
            }
        }
        if let (true, Some(Row::Set(s))) = (self.drag, self.row()) {
            let i = self.selected[self.page].saturating_sub(self.first[self.page]);
            let b = l.bar(i);
            let v = super::game_page_model::at(s, (x - b.x) as f64 / b.w as f64);
            if let Some(m) = &mut self.model {
                if m.get(s) != v {
                    m.set(s, &v);
                    if tried_at_once(s) {
                        try_now(s, &v);
                    }
                }
            }
        }
        // the wheel scrolls three rows; the selection comes along
        let wheel = if dz > 0 { -3 } else if dz < 0 { 3 } else { 0 };
        self.scroll(l, wheel);
    }

    fn scroll(&mut self, l: &Layout, wheel: i32) {
        let (p, n) = (self.page, self.rows().len());
        if wheel != 0 {
            let last = n.saturating_sub(l.rows) as i32;
            let to = (self.first[p] as i32 + wheel).clamp(0, last);
            let moved = to - self.first[p] as i32;
            self.first[p] = to as usize;
            if moved != 0 && self.selected[p] < n {
                self.select((self.selected[p] as i32 + moved).clamp(0, n as i32 - 1) as usize);
                self.skip_heads(p, moved.signum());
            }
        }
        // the buttons are always there: the rows stay as they are
        if self.selected[p] < n {
            self.first[p] = super::game_page_model::scrolled(self.first[p], self.selected[p], n, l.rows);
        }
    }

    // ---- Saving ----

    unsafe fn save(&mut self) {
        let State { ini, model: Some(m), running, .. } = self else { return };
        if !m.changed() {
            sound(SOUND_YES);
            return close();
        }
        let can = |s: &Setting, v: &[u8]| unsafe { live::can_apply_value(&dotted(s), &super::game_page_model::lossy(v)) };
        let runs = |c: &Change| running.iter().any(|s| core::ptr::eq(s.0, c.set) && s.1.eq_ignore_ascii_case(&c.new));
        let mut p = plan(m.ini_changes(), &can, &runs);
        // The file first: when it cannot be written nothing else happens.
        let quiet: Vec<Change> = p.quiet.iter().map(|q| Change { set: q.0.set, old: q.0.old.clone(), new: q.0.new.clone() }).collect();
        let written = write_pending(ini, &p.pending)
            .and_then(|_| pending::forget(ini, &quiet))
            .and_then(|_| save_changed(ini, &[], &values(&quiet, false)).map(|_| ()))
            .and_then(|_| m.bindings_changed().map_or(Ok(()), |t| ini.set_section(c"KeyBindings", &t)))
            .and_then(|_| m.console_changed().map_or(Ok(()), |t| ini.set_section(c"ConsoleKeys", &t)));
        if let Err(e) = written {
            log(&format!("cannot write summonerfix.ini (error {e})"));
            sound(SOUND_NO);
            return self.say(format!("Windows did not let the game write summonerfix.ini (error {e}). Nothing was saved."));
        }
        save_cfg(&m.cfg_changes());
        let mut note = String::new();
        let now: Vec<Change> = p.quiet.into_iter().filter(|q| q.1).map(|q| q.0).collect();
        m.accept();
        // What the running game refuses is not saved: the next start would only be refused too.
        if let Err(e) = apply(running, &now, false) {
            log(&format!("not applied: {e}"));
            if let Err(e) = save_changed(ini, &[], &values(&now, true)) {
                log(&format!("cannot write summonerfix.ini (error {e})"));
            }
            m.put_back(&now);
            note = e;
        }
        let before = ran(running, &p.live);
        if let Err(e) = apply(running, &p.live, false) {
            log(&format!("not applied: {e}"));
            m.put_back(&p.live);
            p.live.clear();
            note = e;
        }
        if !note.is_empty() {
            note = format!("{}. The new display settings were not saved", sentence(&note));
        }
        log(&format!("saved; {} asked about now, {} after the restart{}", p.live.len(), p.pending.len(), if p.restart { ", restart needed" } else { "" }));
        sound(SOUND_YES);
        if !p.live.is_empty() {
            let text = format!("{}The new display settings are in use. Do you want to keep them?", if note.is_empty() { note } else { note + ". " });
            self.ask = Some(Ask { what: Question::KeepLive(p.live, before, p.restart), text: text.into(), buttons: KEEP, focus: 1, until: GetTickCount64() + ASK_MS });
        } else if p.restart {
            self.ask_restart(&note);
        } else if !note.is_empty() {
            self.say(note + ".");
        } else {
            close();
        }
    }

    fn say(&mut self, text: String) {
        self.ask = Some(Ask { what: Question::Say, text, buttons: &["OK"], focus: 0, until: 0 });
    }

    unsafe fn ask_restart(&mut self, note: &str) {
        let note = if note.is_empty() { String::new() } else { format!("{}. ", sentence(note)) };
        let (text, buttons): (_, &[&str]) = if gameseq_get_state() == STATE_PLAY {
            ("Some of the saved settings need a restart of the game. Everything since your last saved game would be lost.", &["Restart now", "Go back"])
        } else {
            ("Some of the saved settings need a restart of the game.", &["Restart now", "Later"])
        };
        self.ask = Some(Ask { what: Question::Restart, text: format!("{note}{text}"), buttons, focus: 1, until: 0 });
    }

    unsafe fn ask_event(&mut self, e: Ev) {
        let Some(a) = &mut self.ask else { return };
        let n = a.buttons.len();
        match e {
            Ev::Key(key::ESC, false) => self.answer(n - 1),
            Ev::Key(key::ENTER | key::ENTER_PAD | key::SPACE, false) => {
                let f = a.focus;
                self.answer(f);
            }
            Ev::Key(key::LEFT | key::UP, _) => a.focus = (a.focus + n - 1) % n,
            Ev::Key(key::RIGHT | key::DOWN | key::TAB, _) => a.focus = (a.focus + 1) % n,
            _ => {}
        }
    }

    unsafe fn ask_frame(&mut self, s: &pic::Screen, l: &Layout, (x, y): (i32, i32), pressed: bool) {
        let Some(a) = &self.ask else { return };
        if a.until != 0 && GetTickCount64() >= a.until {
            log("no answer in 15 seconds");
            return self.answer(a.buttons.len() - 1);
        }
        let (_, b) = l.ask(pic::ask_lines(s, l, a).len(), a.buttons.len());
        if let Some(i) = (0..a.buttons.len()).find(|&i| pressed && b[i].has(x, y)) {
            self.answer(i);
        }
    }

    /// Button 0 is yes, the last one no.
    unsafe fn answer(&mut self, button: usize) {
        let Some(a) = self.ask.take() else { return };
        let yes = button == 0;
        sound(if yes { SOUND_YES } else { SOUND_NO });
        match a.what {
            Question::Say => {}
            Question::KeepLive(c, before, restart) => {
                if yes {
                    if let Err(e) = pending::forget(&self.ini, &c).and_then(|_| save_changed(&self.ini, &[], &values(&c, false)).map(|_| ())) {
                        log(&format!("cannot write summonerfix.ini (error {e})"));
                        return self.say(format!("Windows did not let the game write summonerfix.ini (error {e}). The settings last until you leave the game."));
                    }
                    log("the new display settings are kept");
                } else {
                    // what ran before, which is not what the file has when that one waits for a restart
                    if let Err(e) = apply(&mut self.running, &before, true) {
                        log(&format!("the old display settings: {e}"));
                    }
                    if let Some(m) = &mut self.model {
                        m.put_back(&c);
                    }
                    log("the old display settings are back");
                }
                if restart {
                    self.ask_restart("");
                } else if yes {
                    close();
                }
            }
            Question::KeepStarted => {
                let r = if yes { pending::keep(&self.ini) } else { pending::put_back(&self.ini) };
                log(&format!("after the restart: {}, {r:?}", if yes { "kept" } else { "the old settings are back in the file" }));
                if yes {
                    close();
                } else {
                    self.ask_restart("The old settings are back");
                }
            }
            Question::Restart if yes => {
                match super::restart() {
                    Ok(()) => {
                        log("restart");
                        close();
                        gameseq_set_state(STATE_QUIT);
                    }
                    Err(e) => self.say(format!("Windows could not start the game again (error {e}). Leave it and start it yourself.")),
                }
            }
            Question::Restart => close(),
        }
        if self.ask.is_none() && self.model.is_none() && is_open() {
            close(); // only a question was open
        }
    }
}

fn command_row(r: Row) -> bool {
    matches!(r, Row::Console(_) | Row::NewConsole)
}

/// The new values, and the old ones for the question after the restart.
unsafe fn write_pending(ini: &Ini, c: &[Change]) -> Result<(), u32> {
    if c.is_empty() {
        return Ok(());
    }
    pending::record(ini, c)?;
    save_changed(ini, &[], &values(c, false)).map(|_| ())
}

/// The same changes, with what the game runs with as the old values.
fn ran(running: &[(&'static Setting, Vec<u8>)], c: &[Change]) -> Vec<Change> {
    let old = |c: &Change| running.iter().find(|r| core::ptr::eq(r.0, c.set)).map_or(c.old.clone(), |r| r.1.clone());
    c.iter().map(|c| Change { set: c.set, old: old(c), new: c.new.clone() }).collect()
}

fn sentence(s: &str) -> String {
    let s = s.trim_end_matches('.');
    format!("{}{}", s[..1].to_uppercase(), &s[1..])
}

/// The running game takes the new values (`old`: the old ones again).
unsafe fn apply(running: &mut [(&'static Setting, Vec<u8>)], c: &[Change], old: bool) -> Result<(), String> {
    if c.is_empty() {
        return Ok(());
    }
    let list: Vec<(String, String)> = c.iter().map(|c| (dotted(c.set), super::game_page_model::lossy(if old { &c.old } else { &c.new }))).collect();
    let list: Vec<(&str, &str)> = list.iter().map(|c| (&c.0[..], &c.1[..])).collect();
    live::apply(&list)?;
    for r in running {
        if let Some(c) = c.iter().find(|c| core::ptr::eq(c.set, r.0)) {
            r.1 = if old { c.old.clone() } else { c.new.clone() };
        }
    }
    Ok(())
}

/// summoner.cfg, the way of the game's Options screen (options.rs apply_and_save).
unsafe fn save_cfg(c: &[Change]) {
    if c.is_empty() {
        return;
    }
    let o = &mut *(&raw mut Summoner_options);
    for c in c {
        cfg_put(c.set, o, &c.new);
        if tried_at_once(c.set) {
            try_now(c.set, &c.new);
        }
        if core::ptr::eq(c.set, &t::EAX) && snd_is_eax_enabled() {
            if atoi(&c.new) != 0 { eax_restore_reverb() } else { eax_mute_reverb() }
        }
    }
    summoner_cfg_save();
    options_apply_detail();
}

// ---- The agent ---------------------------------------------------------------------------------------------------------------------------------

/// `settingspage 1|0`, or a page's name.
pub unsafe fn show(what: &[u8]) {
    let page = PAGES.iter().position(|p| p.1.as_bytes().eq_ignore_ascii_case(what));
    if what == b"0" {
        if is_open() {
            cancel();
        }
        return;
    }
    open();
    if let Some(p) = page {
        st().turn_to(p);
    }
}

/// Does every text fit at this game size?
pub unsafe fn fit() -> String {
    let was = covers();
    if !was {
        open();
    }
    let t = st().model.as_ref().map_or(String::new(), |m| pic::fit(m));
    if !was {
        close();
    }
    t
}

const _: () = assert!(matches!(PAGES[0].0, Page::Game));
