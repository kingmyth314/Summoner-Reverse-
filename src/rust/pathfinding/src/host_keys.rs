//! Round 14 stage 2 (2026-12-22, notes/keys_host.md): the in-source host's keys in Rust. `modern/keys.cpp` (the
//! [KeyBindings], [ConsoleKeys], [Game] hotkeys and [Debug] ScriptEditorKey, the hotkey and ini-watcher threads) here, and
//! `experimental/controller.cpp` (the XInput pad) in `host_keys/controller.rs`. The glue `modern/rust_host_keys.cpp`
//! defines the public C++ names and picks the side with `[Debug] RustHost`; the C++ stays whole as `cpp_*`.
//!
//! Threads. The hotkey thread writes `frametime_divisor` and the speed state, the watcher thread swaps the binding and
//! console-key sets, while the game thread reads them. The C++ has those races with `volatile`; here every value shared
//! between threads is an atomic (relaxed, except the set pointers: release on the swap, acquire on the read), and the game's
//! `frametime_divisor` is stored through an atomic view of its address. Nothing on the two threads allocates; indexes are
//! masked, so no bounds check can panic. No `&mut` to a static lives across a Win32 call.
//!
//! Faults (`[Debug] RustKeysFault`, test-only): 1 a [KeyBindings] game key one higher; 2 a [ConsoleKeys] command run for
//! the key one scan code higher; 3 the [Game] SpeedFactor one higher (the badge and the "hotkeys:" log line). 0 = none.
#![allow(clippy::missing_safety_doc, static_mut_refs)]

#[path = "host_keys/keynames.rs"]
pub mod keynames;
#[path = "host_keys/sys.rs"]
pub mod sys;
#[path = "host_keys/controller.rs"]
pub mod controller;

use core::ffi::{c_char, c_int, c_void};
use core::sync::atomic::{AtomicBool, AtomicI32, AtomicPtr, AtomicU32, AtomicU8, Ordering::*};
use keynames::{Bindings, KEY_MOUSE_BASE, KEY_MOUSE_COUNT};
use sys::*;

// ---- the switches ----------------------------------------------------------------------------------------------------

/// `[Debug] RustKeysFault` (read at the first init; the difftest sets it directly).
static FAULT: AtomicI32 = AtomicI32::new(-1);

pub fn fault() -> i32 {
    let f = FAULT.load(Relaxed);
    if f >= 0 {
        return f;
    }
    let v = unsafe { host_keys_c_ini_int(cs!("Debug"), cs!("RustKeysFault"), 0) };
    let v = if (1..=3).contains(&v) { v } else { 0 };
    FAULT.store(v, Relaxed);
    if v != 0 {
        unsafe { klog!("keys (rust): planted fault %d ([Debug] RustKeysFault, test only)", v) };
    }
    v
}

/// The difftest's mutants (tools/rust-host_keys-difftest.mjs); never in the game's library.
#[cfg(host_keys_difftest)]
pub static MUTANT: AtomicI32 = AtomicI32::new(0);
#[inline(always)]
pub fn mutant(n: i32) -> bool {
    #[cfg(host_keys_difftest)]
    {
        MUTANT.load(Relaxed) == n
    }
    #[cfg(not(host_keys_difftest))]
    {
        let _ = n;
        false
    }
}

#[inline]
unsafe fn g() -> &'static HostKeysGlobals {
    &*host_keys_c_globals()
}

// ---- the binding sets ------------------------------------------------------------------------------------------------

static KEYS_ON: AtomicBool = AtomicBool::new(false);
static mut KEY_SETS: [Bindings; 2] = [Bindings::ZERO; 2];
/// The set in use; the other one is filled on a reload (one pointer store: readers see the old set or the new one).
static KEY_BIND: AtomicPtr<Bindings> = AtomicPtr::new(core::ptr::null_mut());
/// modern_key_mark_raw: codes pass unchanged while it runs.
static KEY_INJECTING: AtomicI32 = AtomicI32::new(0);
/// game key code -> the physical key that last produced it.
static KEY_PHYSICAL: [AtomicU8; 256] = [const { AtomicU8::new(0) }; 256];
static mut KEY_LAST_SECTION: [u8; 8192] = [0; 8192];
static mut SECTION: [u8; 8192] = [0; 8192];

#[inline]
fn key_bind() -> *mut Bindings {
    let p = KEY_BIND.load(Acquire);
    if p.is_null() {
        (&raw mut KEY_SETS) as *mut Bindings   // &key_sets[0], the C++ initial value
    } else {
        p
    }
}

/// modern_key_bind: the game key a physical key code gives (key_mark, after the layout swap).
pub unsafe fn key_bind_code(code: c_int) -> c_int {
    if !KEYS_ON.load(Relaxed) || KEY_INJECTING.load(Relaxed) != 0 || !(0..256).contains(&code) {
        return code;
    }
    let c = (*key_bind()).map[code as usize] as c_int;
    if !mutant(6) {   // mutant 6: the physical key not recorded
        KEY_PHYSICAL[(c & 0xff) as usize].store(code as u8, Relaxed);
    }
    c
}

/// modern_key_physical.
pub fn key_physical(code: c_int) -> c_int {
    if KEYS_ON.load(Relaxed) {
        KEY_PHYSICAL[(code & 0xff) as usize].load(Relaxed) as c_int
    } else {
        code & 0xff
    }
}

/// modern_key_mark_raw: a game key code through key_mark, not remapped.
pub unsafe fn key_mark_raw(code: c_int, down: c_int) {
    KEY_INJECTING.store(1, Relaxed);
    host_keys_c_key_mark(code, down, 0);
    KEY_INJECTING.store(0, Relaxed);
}

/// A mouse button (0-4) went down or up: its binding, or the default for left, right and middle.
unsafe fn mouse_event(button: c_int, down: bool) {
    let to = if KEYS_ON.load(Relaxed) { (*key_bind()).mouse_to[(button as usize) % KEY_MOUSE_COUNT] as c_int } else { -1 };
    if to < 0 {
        if button < 3 {
            host_keys_c_mouse_mark_button(button, down as c_int);
        }
    } else if to >= KEY_MOUSE_BASE {
        host_keys_c_mouse_mark_button(to - KEY_MOUSE_BASE, down as c_int);
    } else {
        key_mark_raw(to, down as c_int);
    }
}

/// modern_mouse_button.
pub unsafe fn mouse_button(button: c_int, down: bool) {
    mouse_event(button, down);
}

// ---- [KeyBindings] ---------------------------------------------------------------------------------------------------

unsafe fn log_bad(line: *const u8) {
    klog!("key bindings: ignoring \"%s\" (unknown key name or unsupported combination)", line as *const c_char);
}

/// Re-reads [KeyBindings]; false when the section text did not change.
unsafe fn load_bindings(initial: bool) -> bool {
    let section = (&raw mut SECTION) as *mut u8;
    let last = (&raw mut KEY_LAST_SECTION) as *mut u8;
    let mut len = GetPrivateProfileSectionA(cs!("KeyBindings"), section as *mut c_char, 8192, host_keys_c_ini_path()) as usize;
    if len == 0 {
        *section = 0;
        *section.add(1) = 0;
    }
    if len + 2 > 8192 {
        len = 8190;   // GetPrivateProfileSection returns at most size - 2
    }
    if !initial && core::slice::from_raw_parts(section, len + 2) == core::slice::from_raw_parts(last, len + 2) {
        return false;
    }
    core::ptr::copy_nonoverlapping(section, last, len + 2);
    let sets = (&raw mut KEY_SETS) as *mut Bindings;
    let next = if key_bind() == sets { sets.add(1) } else { sets };
    let count = keynames::key_parse_section(section, &mut *next, Some(log_bad));
    if fault() == 1 {
        // planted fault 1: every bound game key one higher
        let n = &mut *next;
        for i in 0..256 {
            if n.map[i] as usize != i && n.map[i] != keynames::KEY_DEAD {
                n.map[i] = n.map[i].wrapping_add(1);
            }
        }
    }
    KEY_BIND.store(next, Release);
    let nx = &*next;
    let mut a = [0u8; 8];
    let mut b = [0u8; 8];
    for i in 0..256usize {
        if nx.key_mouse[i] >= 0 {
            log_acts(keynames::key_name_of(i as i32, &mut a), keynames::key_name_of(KEY_MOUSE_BASE + nx.key_mouse[i] as i32, &mut b));
        } else if nx.map[i] as usize != i {
            log_acts(keynames::key_name_of(i as i32, &mut a), keynames::key_name_of(nx.map[i] as i32, &mut b));
        }
    }
    for i in 0..KEY_MOUSE_COUNT {
        if nx.mouse_to[i] >= 0 {
            log_acts(keynames::key_name_of(KEY_MOUSE_BASE + i as i32, &mut a), keynames::key_name_of(nx.mouse_to[i] as i32, &mut b));
        }
    }
    klog!("key bindings: %d %s", count, if initial { cs!("loaded") } else { cs!("reloaded") });
    true
}

/// "key bindings: A acts as B" (names copied into terminated buffers).
unsafe fn log_acts(a: &[u8], b: &[u8]) {
    let mut x = [0u8; 16];
    let mut y = [0u8; 16];
    let (na, nb) = (a.len().min(15), b.len().min(15));
    x[..na].copy_from_slice(&a[..na]);
    y[..nb].copy_from_slice(&b[..nb]);
    klog!("key bindings: %s acts as %s", x.as_ptr() as *const c_char, y.as_ptr() as *const c_char);
}

// ---- [ConsoleKeys] ---------------------------------------------------------------------------------------------------

const CONSOLE_CMD_LEN: usize = 96;
#[repr(C)]
struct ConsoleKeys {
    cmd: [[u8; CONSOLE_CMD_LEN]; 256],
}
static mut CK_SETS: [ConsoleKeys; 2] = [const { ConsoleKeys { cmd: [[0; CONSOLE_CMD_LEN]; 256] } }; 2];
static CK: AtomicPtr<ConsoleKeys> = AtomicPtr::new(core::ptr::null_mut());
static mut CK_BUF: [u8; 8192] = [0; 8192];

#[inline]
fn ck() -> *mut ConsoleKeys {
    let p = CK.load(Acquire);
    if p.is_null() {
        (&raw mut CK_SETS) as *mut ConsoleKeys
    } else {
        p
    }
}

/// lstrcpynA: at most n - 1 bytes, always terminated.
unsafe fn lstrcpyn(dst: *mut u8, src: *const u8, n: usize) {
    let mut i = 0;
    while i + 1 < n && *src.add(i) != 0 {
        *dst.add(i) = *src.add(i);
        i += 1;
    }
    *dst.add(i) = 0;
}

unsafe fn load_console_keys() {
    let sets = (&raw mut CK_SETS) as *mut ConsoleKeys;
    let cur = ck();
    let next = if cur == sets { sets.add(1) } else { sets };
    core::ptr::write_bytes(next as *mut u8, 0, core::mem::size_of::<ConsoleKeys>());
    let buf = (&raw mut CK_BUF) as *mut u8;
    let n = GetPrivateProfileSectionA(cs!("ConsoleKeys"), buf as *mut c_char, 8192, host_keys_c_ini_path());
    let mut count = 0;
    let mut line = buf as *const u8;
    while n != 0 && *line != 0 {
        let len = keynames::cstrlen(line);
        let nextline = line.add(len + 1);
        let mut eq = None;
        for k in 0..len {
            if *line.add(k) == b'=' {
                eq = Some(k);
                break;
            }
        }
        let Some(e) = eq else {
            line = nextline;
            continue;
        };
        if *line == b';' || e >= 32 {
            line = nextline;
            continue;
        }
        let mut name = [0u8; 32];
        core::ptr::copy_nonoverlapping(line, name.as_mut_ptr(), e);
        name[e] = 0;
        let scan = keynames::key_parse(name.as_ptr());
        if scan <= 0 || scan > 0xff || *line.add(e + 1) == 0 {
            klog!("console keys: ignored \"%s\"", line as *const c_char);
            line = nextline;
            continue;
        }
        let slot = if fault() == 2 { (scan + 1) & 0xff } else { scan } as usize;   // planted fault 2
        lstrcpyn((*next).cmd[slot].as_mut_ptr(), line.add(e + 1), if mutant(7) { CONSOLE_CMD_LEN - 1 } else { CONSOLE_CMD_LEN });   // mutant 7
        count += 1;
        line = nextline;
    }
    // Logged only on a change: the log is in the watched folder, so every log line would trigger another reload.
    let size = core::mem::size_of::<ConsoleKeys>();
    let changed = core::slice::from_raw_parts(next as *const u8, size) != core::slice::from_raw_parts(cur as *const u8, size);
    CK.store(next, Release);
    if changed {
        klog!("console keys: %d command key(s)", count);
    }
}

unsafe fn run_console_key(scan: c_int) {
    let cmd = (*ck()).cmd[(scan & 0xff) as usize].as_ptr();
    if *cmd == 0 {
        return;
    }
    // Before the first game state the command system is not set up (a console key crashed the game, 2026-10-16).
    if *g().gameseq_state_cur < 1 {
        klog!("console key ignored during start-up: %s", cmd as *const c_char);
        return;
    }
    let mut line = [0u8; CONSOLE_CMD_LEN];
    lstrcpyn(line.as_mut_ptr(), cmd, CONSOLE_CMD_LEN);   // the parser works on its own copy
    klog!("console key: %s", line.as_ptr() as *const c_char);
    host_keys_c_execute_command_line(line.as_ptr() as *const c_char);
}

// ---- [Game] hotkeys and the script editor key ------------------------------------------------------------------------

static CONFIG_VK: AtomicU32 = AtomicU32::new(0);
static SPEED_VK: AtomicU32 = AtomicU32::new(0);
/// SpeedMode: 1 Toggle, 0 Hold.
static SPEED_TOGGLE: AtomicI32 = AtomicI32::new(1);
/// SpeedFactor, as f32 bits (3.0).
static SPEED_FACTOR: AtomicU32 = AtomicU32::new(0x4040_0000);
/// [Debug] ScriptEditorKey, 0 = off.
static EDITOR_SCAN: AtomicI32 = AtomicI32::new(0);
/// fast mode active (the badge, modern/gamma.cpp).
static SPEED_ON: AtomicI32 = AtomicI32::new(0);
/// [Game] SpeedBadge: 1 = draw "FAST xN" while fast mode is on (default).
static SPEED_BADGE: AtomicI32 = AtomicI32::new(1);
/// agent mode's speedkey: 1 = fast mode off, 2 = on.
static AGENT_SPEED_REQ: AtomicI32 = AtomicI32::new(0);

#[inline]
fn speed_factor() -> f32 {
    f32::from_bits(SPEED_FACTOR.load(Relaxed))
}

/// modern_keys_speed_active: the speed factor while fast mode is on, else 0.
pub fn speed_active() -> f32 {
    if SPEED_ON.load(Relaxed) != 0 { speed_factor() } else { 0.0 }
}

/// modern_keys_speed_badge.
pub fn speed_badge() -> bool {
    SPEED_BADGE.load(Relaxed) != 0
}

/// modern_keys_agent_speed.
pub fn agent_speed(on: bool) {
    AGENT_SPEED_REQ.store(if on { 2 } else { 1 }, Relaxed);
}

unsafe fn vk_from_ini(key: *const c_char, def: *const c_char) -> u32 {
    let mut name = [0u8; 32];
    host_keys_c_ini_str(cs!("Game"), key, def, name.as_mut_ptr() as *mut c_char, 32);
    if name[0] == 0 || keynames::cieq(name.as_ptr(), b"none") {
        return 0;
    }
    let scan = keynames::key_parse(name.as_ptr());
    let vk = if scan > 0 {
        MapVirtualKeyA(((scan & 0x7f) | if scan & 0x80 != 0 { 0xe000 } else { 0 }) as u32, 3 /* MAPVK_VSC_TO_VK_EX */)
    } else {
        0
    };
    if vk == 0 {
        klog!("hotkeys: unknown key \"%s\" for %s", name.as_ptr() as *const c_char, key);
    }
    vk
}

unsafe fn load_game_keys() {
    let config = vk_from_ini(cs!("ConfigKey"), cs!("F10"));
    let speed = vk_from_ini(cs!("SpeedKey"), cs!("F11"));
    let mut f = [0u8; 16];
    host_keys_c_ini_str(cs!("Game"), cs!("SpeedFactor"), cs!("3"), f.as_mut_ptr() as *mut c_char, 16);
    let mut factor = atof(f.as_ptr() as *const c_char) as f32;
    if fault() == 3 {
        factor += 1.0;   // planted fault 3
    }
    if factor < 1.0 {
        factor = 1.0;
    }
    let top = if mutant(9) { 9.0 } else { 8.0 };   // mutant 9: SpeedFactor up to 9
    if factor > top {
        factor = top;
    }
    if config != CONFIG_VK.load(Relaxed) || speed != SPEED_VK.load(Relaxed) || factor != speed_factor() {
        klog!("hotkeys: config key vk 0x%02X, speed key vk 0x%02X, speed x%.1f", config, speed, factor as f64);
    }
    let mut mode = [0u8; 16];
    host_keys_c_ini_str(cs!("Game"), cs!("SpeedMode"), cs!("Toggle"), mode.as_mut_ptr() as *mut c_char, 16);
    let toggle = !keynames::cieq(mode.as_ptr(), b"Hold") as i32;
    if toggle != SPEED_TOGGLE.load(Relaxed) {
        klog!("hotkeys: speed key mode %s", if toggle != 0 { cs!("toggle") } else { cs!("hold") });
    }
    let badge = (host_keys_c_ini_int(cs!("Game"), cs!("SpeedBadge"), 1) != 0) as i32;
    if badge != SPEED_BADGE.load(Relaxed) {
        klog!("hotkeys: fast-mode badge %s", if badge != 0 { cs!("on") } else { cs!("off") });
    }
    SPEED_BADGE.store(badge, Relaxed);
    let mut ed = [0u8; 32];
    host_keys_c_ini_str(cs!("Debug"), cs!("ScriptEditorKey"), cs!(""), ed.as_mut_ptr() as *mut c_char, 32);
    let mut scan = if ed[0] != 0 && !keynames::cieq(ed.as_ptr(), b"none") { keynames::key_parse(ed.as_ptr()) } else { 0 };
    if scan < 0 {
        scan = 0;
    }
    if scan != EDITOR_SCAN.load(Relaxed) {
        klog!("hotkeys: script editor key %s", if scan != 0 { ed.as_ptr() as *const c_char } else { cs!("off") });
    }
    EDITOR_SCAN.store(scan, Relaxed);
    CONFIG_VK.store(config, Relaxed);
    SPEED_VK.store(speed, Relaxed);
    SPEED_FACTOR.store(factor.to_bits(), Relaxed);
    SPEED_TOGGLE.store(toggle, Relaxed);
}

unsafe fn open_config_app() {
    // AllowSetForegroundWindow(ASFW_ANY), looked up as the C++ does.
    type AllowFn = unsafe extern "system" fn(u32) -> i32;
    let p = sys_get_proc(GetModuleHandleA(cs!("user32.dll")), cs!("AllowSetForegroundWindow"));
    if !p.is_null() {
        let allow: AllowFn = core::mem::transmute(p);
        allow(0xffff_ffff);
    }
    let cfg = FindWindowA(cs!("SummonerFixConfig"), core::ptr::null());
    if !cfg.is_null() {
        ShowWindow(cfg, SW_RESTORE);
        let front = SetForegroundWindow(cfg);
        if host_keys_c_trace_on() != 0 {
            ktrace!("ShowWindow config SW_RESTORE");
            ktrace!("SetForegroundWindow config -> %d", (front != 0) as c_int);
        }
        klog!("config hotkey: brought SummonerFixConfig forward");
        return;
    }
    let mut exe = [0u8; MAX_PATH];
    crate::glue::cfmt::snprintf_ms!(exe.as_mut_ptr() as *mut c_char, MAX_PATH, cs!("%s\\SummonerFixConfig.exe"), host_keys_c_dir());
    exe[MAX_PATH - 1] = 0;
    let mut si: STARTUPINFOA = core::mem::zeroed();
    si.cb = core::mem::size_of::<STARTUPINFOA>() as u32;
    let mut pi: PROCESS_INFORMATION = core::mem::zeroed();
    if CreateProcessA(exe.as_ptr() as *const c_char, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), 0, 0,
                      core::ptr::null_mut(), core::ptr::null(), &mut si, &mut pi) != 0 {
        CloseHandle(pi.hThread);
        CloseHandle(pi.hProcess);
        klog!("config hotkey: started %s", exe.as_ptr() as *const c_char);
    } else {
        klog!("config hotkey: cannot start %s (error %lu)", exe.as_ptr() as *const c_char, GetLastError());
    }
}

/// GetProcAddress of the real kernel32 (open_config_app's lookup is never a difftest stand-in).
unsafe fn sys_get_proc(m: HANDLE, name: *const c_char) -> *mut c_void {
    #[link(name = "kernel32")]
    extern "system" {
        #[link_name = "GetProcAddress"]
        fn real_get_proc_address(m: HANDLE, name: *const c_char) -> *mut c_void;
    }
    real_get_proc_address(m, name)
}

/// Polled, so the hotkeys work whatever the game does with keys. Fast mode lowers frametime_divisor: FrameDone reports
/// the frame time divided by it, and everything in the game advances by the reported frame time.
unsafe extern "system" fn poll_hotkeys(_: *mut c_void) -> u32 {
    let (mut config_was, mut speed_was, mut on) = (false, false, false);
    let mut applied = 1.0f32;
    let divisor = AtomicU32::from_ptr(g().frametime_divisor as *mut u32);
    loop {
        Sleep(15);
        let game = host_keys_c_main_wnd();
        let focused = !game.is_null() && GetForegroundWindow() == game;
        let (cvk, svk) = (CONFIG_VK.load(Relaxed), SPEED_VK.load(Relaxed));
        let config_down = cvk != 0 && (GetAsyncKeyState(cvk as i32) as u16 & 0x8000) != 0;
        if config_down && !config_was && focused {
            open_config_app();
        }
        config_was = config_down;
        let speed_down = focused && svk != 0 && (GetAsyncKeyState(svk as i32) as u16 & 0x8000) != 0;
        if SPEED_TOGGLE.load(Relaxed) != 0 {
            if speed_down && !speed_was {
                on = !on;
            }
        } else {
            on = speed_down;
        }
        speed_was = speed_down;
        let req = AGENT_SPEED_REQ.load(Relaxed);
        if req != 0 {
            on = req == 2;
            AGENT_SPEED_REQ.store(0, Relaxed);
        }
        let want = if on { 1.0 / speed_factor() } else { 1.0 };
        if want != applied {
            divisor.store(want.to_bits(), Relaxed);
            applied = want;
            klog!("fast mode %s", if on { cs!("on") } else { cs!("off") });
        }
        SPEED_ON.store(on as i32, Relaxed);
    }
}

/// Re-reads the sections whenever a file in the exe's folder changes (the config app saving the ini).
unsafe extern "system" fn watch_ini(_: *mut c_void) -> u32 {
    let h = FindFirstChangeNotificationA(host_keys_c_dir(), 0, FILE_NOTIFY_CHANGE_LAST_WRITE | FILE_NOTIFY_CHANGE_SIZE);
    if h == INVALID_HANDLE_VALUE {
        klog!("key bindings: cannot watch %s (live reload off)", host_keys_c_dir());
        return 0;
    }
    loop {
        if WaitForSingleObject(h, INFINITE) != WAIT_OBJECT_0 {
            break;
        }
        Sleep(150); // let the writer finish
        load_bindings(false);
        load_game_keys();
        load_console_keys();
        host_keys_c_cheats_load_keys();
        if FindNextChangeNotification(h) == 0 {
            break;
        }
    }
    FindCloseChangeNotification(h);
    0
}

/// On the game thread (os_add_msg_handler): side buttons, keys bound to mouse buttons, console keys, the editor key.
pub extern "C" fn keys_msg_handler(msg: u32, wp: usize, lp: isize) {
    const WM_KEYDOWN: u32 = 0x100;
    const WM_KEYUP: u32 = 0x101;
    const WM_SYSKEYDOWN: u32 = 0x104;
    const WM_SYSKEYUP: u32 = 0x105;
    const WM_XBUTTONDOWN: u32 = 0x20b;
    const WM_XBUTTONUP: u32 = 0x20c;
    unsafe {
        let scan = (((lp >> 16) & 0xff) as c_int) | if lp & 0x0100_0000 != 0 { 0x80 } else { 0 };
        if (msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN) && lp & 0x4000_0000 == 0 {
            let ed = EDITOR_SCAN.load(Relaxed);
            if ed != 0 && scan == ed && *g().gameseq_state_cur == 4 {
                let flags = g().game_flags;
                *flags ^= 0x80;
                klog!("script editor %s", if *flags & 0x80 != 0 { cs!("on") } else { cs!("off") });
            }
            run_console_key(scan);
            host_keys_c_cheat_key(scan); // [Cheats] GoldKey, SkillPointKey (experimental/cheats.cpp)
        }
        match msg {
            WM_XBUTTONDOWN | WM_XBUTTONUP => {
                let hi = (wp >> 16) & 0xffff;
                if hi == 1 || hi == 2 {
                    mouse_event(if hi == 1 { 3 } else { 4 }, msg == WM_XBUTTONDOWN);
                }
            }
            WM_KEYDOWN | WM_SYSKEYDOWN | WM_KEYUP | WM_SYSKEYUP => {
                let target = (*key_bind()).key_mouse[(scan & 0xff) as usize] as c_int;
                if target < 0 {
                    return;
                }
                let down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
                if down && lp & 0x4000_0000 != 0 && !mutant(8) {   // mutant 8: auto-repeat presses again
                    return; // auto-repeat
                }
                host_keys_c_mouse_mark_button(target, down as c_int);
            }
            _ => {}
        }
    }
}

/// modern_keys_init: after os_init.
pub unsafe fn keys_init() {
    if host_keys_c_host() == 0 {
        return;
    }
    fault();
    for i in 0..256 {
        KEY_PHYSICAL[i].store(i as u8, Relaxed);
    }
    load_bindings(true);
    load_game_keys();
    load_console_keys();
    KEYS_ON.store(true, Relaxed);
    host_keys_c_add_msg_handler(keys_msg_handler);
    {
        let th = CreateThread(core::ptr::null_mut(), 0, poll_hotkeys, core::ptr::null_mut(), 0, core::ptr::null_mut());
        if host_keys_c_trace_on() != 0 {
            ktrace!("CreateThread keys poll_hotkeys -> %d", (!th.is_null()) as c_int);
        }
        CloseHandle(th);
        let th = CreateThread(core::ptr::null_mut(), 0, watch_ini, core::ptr::null_mut(), 0, core::ptr::null_mut());
        if host_keys_c_trace_on() != 0 {
            ktrace!("CreateThread keys watch_ini -> %d", (!th.is_null()) as c_int);
        }
        CloseHandle(th);
    }
}

// ---- the C ABI (the glue's rs_host_keys_*) ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn rs_host_keys_init() {
    keys_init();
}
#[no_mangle]
pub unsafe extern "C" fn rs_host_keys_bind(code: c_int) -> c_int {
    key_bind_code(code)
}
#[no_mangle]
pub extern "C" fn rs_host_keys_physical(code: c_int) -> c_int {
    key_physical(code)
}
#[no_mangle]
pub unsafe extern "C" fn rs_host_keys_mark_raw(code: c_int, down: c_int) {
    key_mark_raw(code, down);
}
#[no_mangle]
pub unsafe extern "C" fn rs_host_keys_mouse_button(button: c_int, down: c_int) {
    mouse_button(button, down != 0);
}
#[no_mangle]
pub extern "C" fn rs_host_keys_agent_speed(on: c_int) {
    agent_speed(on != 0);
}
#[no_mangle]
pub extern "C" fn rs_host_keys_speed_active() -> f32 {
    speed_active()
}
#[no_mangle]
pub extern "C" fn rs_host_keys_speed_badge() -> c_int {
    speed_badge() as c_int
}

// ---- the difftest's entry points (never in the game's library) ------------------------------------------------------

#[cfg(host_keys_difftest)]
pub mod difftest {
    use super::*;

    /// Everything back to its start value (a new scenario).
    #[no_mangle]
    pub unsafe extern "C" fn rs_host_keys_test_reset(fault: c_int, mutant: c_int) {
        FAULT.store(fault, Relaxed);
        MUTANT.store(mutant, Relaxed);
        KEYS_ON.store(false, Relaxed);
        KEY_SETS = [Bindings::ZERO; 2];
        KEY_BIND.store(core::ptr::null_mut(), Relaxed);
        KEY_INJECTING.store(0, Relaxed);
        for p in KEY_PHYSICAL.iter() {
            p.store(0, Relaxed);
        }
        KEY_LAST_SECTION = [0; 8192];
        SECTION = [0; 8192];
        core::ptr::write_bytes((&raw mut CK_SETS) as *mut u8, 0, core::mem::size_of::<[ConsoleKeys; 2]>());
        CK.store(core::ptr::null_mut(), Relaxed);
        CK_BUF = [0; 8192];
        CONFIG_VK.store(0, Relaxed);
        SPEED_VK.store(0, Relaxed);
        SPEED_TOGGLE.store(1, Relaxed);
        SPEED_FACTOR.store(3.0f32.to_bits(), Relaxed);
        EDITOR_SCAN.store(0, Relaxed);
        SPEED_ON.store(0, Relaxed);
        SPEED_BADGE.store(1, Relaxed);
        AGENT_SPEED_REQ.store(0, Relaxed);
        controller::test_reset();
    }
    /// The watcher thread's reload, called directly.
    #[no_mangle]
    pub unsafe extern "C" fn rs_host_keys_test_reload() {
        load_bindings(false);
        load_game_keys();
        load_console_keys();
        host_keys_c_cheats_load_keys();
    }
    /// The parsers alone.
    #[no_mangle]
    pub unsafe extern "C" fn rs_host_keys_test_key_parse(s: *const c_char) -> c_int {
        keynames::key_parse(s as *const u8)
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_host_keys_test_key_name(code: c_int, out: *mut c_char) {
        let mut b = [0u8; 8];
        let n = keynames::key_name_of(code, &mut b);
        let k = n.len().min(15);
        core::ptr::copy_nonoverlapping(n.as_ptr(), out as *mut u8, k);
        *out.add(k) = 0;
    }
    #[no_mangle]
    pub unsafe extern "C" fn rs_host_keys_test_parse_section(section: *const c_char, out: *mut Bindings) -> c_int {
        keynames::key_parse_section(section as *const u8, &mut *out, None)
    }
    /// The current binding set, the console-key command of a scan code, the speed state.
    #[no_mangle]
    pub unsafe extern "C" fn rs_host_keys_test_state(b: *mut Bindings, cmds: *mut u8, out: *mut i32) {
        *b = *key_bind();
        core::ptr::copy_nonoverlapping((*ck()).cmd.as_ptr() as *const u8, cmds, 256 * CONSOLE_CMD_LEN);
        *out = CONFIG_VK.load(Relaxed) as i32;
        *out.add(1) = SPEED_VK.load(Relaxed) as i32;
        *out.add(2) = SPEED_TOGGLE.load(Relaxed);
        *out.add(3) = SPEED_FACTOR.load(Relaxed) as i32;
        *out.add(4) = EDITOR_SCAN.load(Relaxed);
        *out.add(5) = SPEED_BADGE.load(Relaxed);
        *out.add(6) = KEYS_ON.load(Relaxed) as i32;
    }
}
