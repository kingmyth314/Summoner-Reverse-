//! experimental/autosave.cpp: [Experimental] Autosave (the experimental build only: hooks.rs calls it when the glue says
//! EXPERIMENTAL_BUILD). Rotating files autosave1.sav .. autosave<AutosaveSlots>.sav, every AutosaveMinutes of play and once after a
//! level change, when the game itself would allow a save; written as quicksave writes one.
use super::config::ini_int;
use super::pure::{self, AUTOSAVE_MAX_SAVES, AUTOSAVE_MAX_SLOTS, AUTOSAVE_SETTLE_SECONDS};
use super::sys::*;
use super::{fault, host_cpp};
use core::ffi::{c_char, c_int, c_void};

static mut ON: bool = false;
static mut INTERVAL: f32 = 0.0;
static mut ON_LEVEL: bool = false;
static mut SLOTS: c_int = 0;
static mut PLAY_TIME: f32 = 0.0;
static mut LEVEL_PENDING: bool = false;
static mut LEVEL_SETTLE: f32 = 0.0;
/// The last skip reason logged (0 none; else an index into REASONS + 1): logged again only when it changes.
static mut LAST_SKIP: usize = 0;

const REASONS: [&[u8]; 19] = [
    b"multiplayer\0",
    b"not in gameplay\0",
    b"state change pending\0",
    b"savegame load pending\0",
    b"no character\0",
    b"party dead\0",
    b"cutscene\0",
    b"conversation\0",
    b"scripted sequence\0",
    b"paused\0",
    b"menu open\0",
    b"message box\0",
    b"HUD hidden\0",
    b"item in use\0",
    b"combat or scripted event (savegame_location_allowed 1)\0",
    b"not in this area (savegame_location_allowed 2)\0",
    b"summon emerging (savegame_location_allowed 3)\0",
    b"savegame_location_allowed refused\0",
    b"\0",
];

unsafe fn flags_any(bits: &[usize]) -> bool {
    let mut m: i64 = 0;
    for &b in bits {
        m |= k(b);
    }
    (ft_game_flags() as i64 & m) != 0
}

unsafe fn multiplayer() -> bool {
    !flags_any(&[K_GF_SINGLE_PLAYER]) || flags_any(&[K_GF_MULTIPLAYER])
}

unsafe fn in_play() -> bool {
    if gameseq_get_state() != 4 || ft_gameseq_state_pending() != 0 {
        return false;
    }
    if game_is_paused() || ft_game_frozen() != 0 {
        return false;
    }
    if flags_any(&[K_GF_CUTSCENE, K_GF_CONVERSATION, K_GF_NO_INPUT, K_GF_PARTY_DEAD]) {
        return false;
    }
    if ft_interface_cur_screen() != 0 {
        return false;
    }
    true
}

/// 0 when a save may be made now, else the reason's index + 1.
unsafe fn blocked() -> usize {
    if multiplayer() {
        return 1;
    }
    if gameseq_get_state() != 4 {
        return 2;
    }
    if ft_gameseq_state_pending() != 0 {
        return 3;
    }
    if ft_savegame_pending_load() != 0 {
        return 4;
    }
    if ft_has_cur_character() == 0 {
        return 5;
    }
    if flags_any(&[K_GF_PARTY_DEAD]) {
        return 6;
    }
    if flags_any(&[K_GF_CUTSCENE, K_GF_ESCAPE_CUTSCENE]) {
        return 7;
    }
    if flags_any(&[K_GF_CONVERSATION]) {
        return 8;
    }
    if flags_any(&[K_GF_NO_INPUT, K_GF_NO_RENDER, K_GF_NO_CLEAR, K_GF_NO_FLIP, K_GF_SCREENSHOT]) {
        return 9;
    }
    if game_is_paused() || ft_game_frozen() != 0 {
        return 10;
    }
    if ft_interface_cur_screen() != 0 {
        return 11;
    }
    if ui_message_box_is_active() {
        return 12;
    }
    if ft_ui_input_locked() != 0 {
        return 13;
    }
    if ft_ui_using_item() != 0 {
        return 14;
    }
    match savegame_location_allowed() {
        0 => 0,
        1 => 15,
        2 => 16,
        3 => 17,
        _ => 18,
    }
}

struct Scan {
    found: [bool; AUTOSAVE_MAX_SLOTS + 1],
    times: [i64; AUTOSAVE_MAX_SLOTS + 1],
}

unsafe extern "C" fn scan_one(ctx: *mut c_void, name: *const c_char, time: i64) {
    let s = &mut *(ctx as *mut Scan);
    let n = pure::autosave_name_slot(name, SLOTS);
    if n != 0 {
        s.found[n as usize] = true;
        s.times[n as usize] = time;
    }
}

/// The *.sav count and the slot to write (exists: that file is there).
unsafe fn pick_slot(count: &mut c_int) -> (c_int, bool) {
    let mut s = Scan { found: [false; AUTOSAVE_MAX_SLOTS + 1], times: [0; AUTOSAVE_MAX_SLOTS + 1] };
    *count = ft_find_saves(scan_one, &mut s as *mut Scan as *mut c_void);
    pure::autosave_pick(&s.found, &s.times, SLOTS)
}

unsafe fn write(why: *const c_char) -> bool {
    let mut filename = [0 as c_char; 32];
    let mut level_name = [0 as c_char; 128];
    let mut description = [0 as c_char; 256];
    let mut clock = [0 as c_char; 16];
    let mut count: c_int = 0;

    let (slot, exists) = pick_slot(&mut count);
    if !exists && count >= AUTOSAVE_MAX_SAVES {
        exp_log!(cs!("autosave: skipped (%s): %d savegames, the Load screen shows no more"), why, count);
        return false;
    }
    sprintf!(filename.as_mut_ptr(), cs!("autosave%d.sav"), slot);

    level_format_display_name(level_name.as_mut_ptr(), ft_cur_level_index());
    let mut now: i64 = 0;
    modern_repro_time(&mut now); // the fixed clock under repeatable runs, else time() (as the C++ under MODERN_BUILD)
    let t = _localtime64(&now);
    clock[0] = 0;
    if !t.is_null() {
        let (hour, pm) = pure::autosave_hour((*t).tm_hour);
        sprintf!(clock.as_mut_ptr(), cs!("%d:%02d %s"), hour, (*t).tm_min, if pm { cs!("pm") } else { cs!("am") });
    }
    let shown = if fault() == 2 { slot + 1 } else { slot }; // planted fault 2: the description's number one higher
    snprintf_ms!(description.as_mut_ptr(), 256 - 1, cs!("Autosave %d - %s - %s"), shown, level_name.as_ptr(), clock.as_ptr());
    description[256 - 1] = 0;

    // As quicksave (0x40e7c0): the thumbnail, the conversation state, then the file.
    saveload_capture_thumbnail();
    ft_game_flags_or(k(K_GF_NO_FLIP) as c_int); // this frame has the thumbnail in its corner: do not show it
    ft_conversation_save_state();
    if ft_savegame_write(filename.as_ptr(), description.as_ptr()) == 0 {
        exp_log!(cs!("autosave: FAILED to write %s (%s)"), filename.as_ptr(), why);
        hud_show_message(cs!("Autosave failed."));
        return false;
    }
    exp_log!(cs!("autosave: wrote %s (%s, %s, level %d %s, game time %.0f s, %d savegames): \"%s\""), filename.as_ptr(), why,
            if exists { cs!("replaced the oldest") } else { cs!("new slot") }, ft_cur_level_index(), ft_level_filename(),
            ft_level_time() as f64, if exists { count } else { count + 1 }, description.as_ptr());
    if ft_hud_message_free() != 0 {
        hud_show_message(cs!("Autosave"));
    }
    true
}

/// exp_autosave_init's Rust body.
pub unsafe fn init() {
    ON = ini_int(cs!("Experimental"), cs!("Autosave"), 0) != 0;
    let (minutes, interval) = pure::autosave_minutes(ini_int(cs!("Experimental"), cs!("AutosaveMinutes"), 5));
    INTERVAL = interval;
    ON_LEVEL = ini_int(cs!("Experimental"), cs!("AutosaveOnLevelChange"), 1) != 0;
    SLOTS = pure::autosave_slots(ini_int(cs!("Experimental"), cs!("AutosaveSlots"), 3));
    PLAY_TIME = 0.0;
    LEVEL_PENDING = false;
    LEVEL_SETTLE = 0.0;
    LAST_SKIP = 0;
    exp_log!(cs!("autosave: %s, every %d min of play (0 = never), on level change %d, %d slots"),
            if ON { cs!("on") } else { cs!("off") }, minutes, ON_LEVEL as c_int, SLOTS);
}

/// exp_autosave_frame's Rust body.
pub unsafe fn frame() {
    if !ON {
        return;
    }
    if in_play() {
        let dt = ft_reported_frametime();
        PLAY_TIME = pure::add_f(PLAY_TIME, dt);
        if LEVEL_PENDING {
            LEVEL_SETTLE = pure::add_f(LEVEL_SETTLE, dt);
        }
    }
    let why = if LEVEL_PENDING && LEVEL_SETTLE >= AUTOSAVE_SETTLE_SECONDS {
        cs!("level change")
    } else if INTERVAL > 0.0 && PLAY_TIME >= INTERVAL {
        cs!("timer")
    } else {
        return;
    };
    let b = blocked();
    if b != 0 {
        if b != LAST_SKIP {
            exp_log!(cs!("autosave: waiting (%s): %s"), why, REASONS[b - 1].as_ptr() as *const c_char);
        }
        LAST_SKIP = b;
        return;
    }
    LAST_SKIP = 0;
    // Written or not, start over: a failed write is not retried every frame.
    write(why);
    PLAY_TIME = 0.0;
    LEVEL_PENDING = false;
    LEVEL_SETTLE = 0.0;
}

/// exp_autosave_level_loaded's Rust body.
pub unsafe fn level_loaded(ok: bool) {
    if !ON {
        return;
    }
    LAST_SKIP = 0;
    LEVEL_SETTLE = 0.0;
    LEVEL_PENDING = false;
    if !ok {
        return;
    }
    if ft_savegame_pending_load() != 0 {
        // A savegame is being loaded: the player's own save point, so no autosave, and the timer starts over.
        PLAY_TIME = 0.0;
        exp_log!(cs!("autosave: level %d (%s) loaded from a savegame: no autosave, timer reset"), ft_cur_level_index(),
                ft_level_filename());
        return;
    }
    if multiplayer() || !ON_LEVEL {
        return;
    }
    LEVEL_PENDING = true;
    exp_log!(cs!("autosave: level %d (%s) loaded: autosave after %.0f s in play"), ft_cur_level_index(), ft_level_filename(),
            AUTOSAVE_SETTLE_SECONDS as f64);
}

#[export_name = "_Z17exp_autosave_initv"]
pub unsafe extern "C" fn exp_autosave_init() {
    if host_cpp() {
        return (ft_cpp.exp_autosave_init.unwrap())();
    }
    init();
}

#[export_name = "_Z18exp_autosave_framev"]
pub unsafe extern "C" fn exp_autosave_frame() {
    if host_cpp() {
        return (ft_cpp.exp_autosave_frame.unwrap())();
    }
    frame();
}

#[export_name = "_Z25exp_autosave_level_loadedb"]
pub unsafe extern "C" fn exp_autosave_level_loaded(ok: bool) {
    if host_cpp() {
        return (ft_cpp.exp_autosave_level_loaded.unwrap())(ok);
    }
    level_loaded(ok);
}

#[export_name = "_Z20exp_autosave_enabledv"]
pub unsafe extern "C" fn exp_autosave_enabled() -> bool {
    if host_cpp() {
        return (ft_cpp.exp_autosave_enabled.unwrap())();
    }
    ON
}
