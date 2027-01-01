//! Agent mode (modern/agent.cpp): the protocol of tools/agent.mjs (a thread polls <game>\agent\cmd.txt, runs the
//! commands, writes agent\result.txt atomically; ready.txt says it listens), the commands, and frame mode (a script
//! handed to the game thread and run at GameTick's frame boundaries, with "atframe" / "waitframes" and the commands
//! that wait on the wall clock turned into frame steps). The same result lines, byte for byte: every line is formatted
//! as the C++'s `_vsnprintf` does (cfmt.rs).
//!
//! Game calls go through the glue's harness_* shims; the call commands (call0, calli, callt, callstr, savenow and the
//! test helpers) call Sum.exe addresses through the address table, as the C++ does.
#![allow(static_mut_refs)]
#![allow(clippy::missing_safety_doc)]

use super::fields::*;
use super::sys::*;
use super::trace::{living_first, obj_first};
use core::ffi::{c_char, c_int, c_void};
use core::sync::atomic::{AtomicI32, AtomicU32, Ordering};

const OUT_SIZE: usize = 16384;
static mut AGENT_DIR: [u8; MAX_PATH] = [0; MAX_PATH];
static mut OUT: [u8; OUT_SIZE] = [0; OUT_SIZE];
static mut OUT_LEN: usize = 0;

/// One result line (agent.cpp's out: bounded; past the end lines are dropped).
/// The arguments are evaluated before the size test, as a C++ call does: many commands act inside an argument (`run_sync(..)`), and until
/// 2026-12-24 such a command did not run once the buffer was full (round 15, fault F2: items-popup). Each `v` below is a new variable.
macro_rules! out {
    (@bind $fmt:literal [$($v:ident)*] $a:expr, $($rest:expr,)*) => {
        match $a { v => out!(@bind $fmt [$($v)* v] $($rest,)*) }
    };
    (@bind $fmt:literal [$($v:ident)*]) => {
        if OUT_LEN + 3 <= OUT_SIZE {
            let room = OUT_SIZE - OUT_LEN - 2;
            let p = OUT.as_mut_ptr().add(OUT_LEN) as *mut c_char;
            let mut n = snprintf_ms!(p, room, cs!($fmt) $(, $v)*) as isize;
            if n < 0 || n as usize >= room {
                n = memchr_len(p as *const u8, room) as isize;
            }
            OUT_LEN += n as usize;
            OUT[OUT_LEN] = b'\n';
            OUT_LEN += 1;
            OUT[OUT_LEN] = 0;
        }
    };
    ($fmt:literal $(, $a:expr)* $(,)?) => {{
        #[allow(unused_unsafe)]
        unsafe {
            out!(@bind $fmt [] $($a,)*)
        }
    }};
}

/// memchr(p, 0, room): the offset of the first NUL, or room.
unsafe fn memchr_len(p: *const u8, room: usize) -> usize {
    for k in 0..room {
        if *p.add(k) == 0 {
            return k;
        }
    }
    room
}

unsafe fn path_of(dst: &mut [u8; MAX_PATH], name: *const c_char) {
    snprintf_ms!(dst.as_mut_ptr() as *mut c_char, MAX_PATH, cs!("%s\\%s"), AGENT_DIR.as_ptr(), name);
    dst[MAX_PATH - 1] = 0;
}

// ---- game-thread calls ----
const WM_MODERN_AGENT_RUN: u32 = WM_APP + 0x5a1;
static SYNC_DONE: AtomicI32 = AtomicI32::new(0);
static GAME_TID: AtomicU32 = AtomicU32::new(0);
type Body = unsafe extern "C" fn(*mut c_void);

extern "C" fn msg_handler(msg: u32, w: usize, l: isize) {
    if msg == WM_MODERN_AGENT_RUN {
        unsafe {
            let f: Body = core::mem::transmute(w);
            f(l as *mut c_void);
        }
        SYNC_DONE.store(1, Ordering::SeqCst);
    }
}

#[inline]
unsafe fn on_game_thread() -> bool {
    let t = GAME_TID.load(Ordering::SeqCst);
    t != 0 && GetCurrentThreadId() == t
}

/// fn(arg) on the game thread, waiting up to 10 s; a plain call on the game thread itself (frame mode).
unsafe fn run_sync(f: Body, arg: *mut c_void) -> bool {
    super::count(super::C_GAME_CALLS);
    if on_game_thread() {
        f(arg);
        return true;
    }
    let wnd = harness_main_wnd();
    SYNC_DONE.store(0, Ordering::SeqCst);
    if wnd.is_null() || PostMessageA(wnd, WM_MODERN_AGENT_RUN, f as usize, arg as isize) == 0 {
        return false;
    }
    let mut i = 0;
    while i < 2000 && SYNC_DONE.load(Ordering::SeqCst) == 0 {
        Sleep(5);
        i += 1;
    }
    if SYNC_DONE.load(Ordering::SeqCst) == 0 {
        hlog!("agent: a game-thread call has not run after 10 s");
    }
    true
}

fn rq(ok: bool) -> *const c_char {
    if ok {
        cs!("requested")
    } else {
        cs!("no window")
    }
}

unsafe fn sum_va(addr: u32) -> *mut c_void {
    let p = harness_sum_va(addr);
    if p.is_null() {
        hlog!("agent: no address for Sum.exe 0x%06X in this exe's table", addr);
    }
    p
}

#[inline(always)]
fn w(x: f32) -> f64 {
    x as f64
}

/// Writes an integer field with the field's own size.
unsafe fn store(p: *mut u8, i: usize, val: i64) {
    match d(i).size {
        1 => *p = val as u8,
        2 => (p as *mut u16).write_unaligned(val as u16),
        4 => (p as *mut u32).write_unaligned(val as u32),
        8 => (p as *mut u64).write_unaligned(val as u64),
        _ => {}
    }
}

// ---- the commands' arguments, kept for the game-thread bodies (agent.cpp's statics) ----
static mut TP_POS: [f32; 3] = [0.0; 3];
static mut TP_LAYER: c_int = 0;
static mut DOORS_RADIUS: f32 = 0.0;
static mut DOOR_INDEX: c_int = 0;
static mut DOOR_OPEN_WANT: c_int = 0;
static mut LEVEL_NAME: [u8; 32] = [0; 32];
static mut LEVEL_SCRIPT: [u8; 32] = [0; 32];
static mut LOAD_FILE: [u8; MAX_PATH] = [0; MAX_PATH];
static mut CALL_ADDR: u32 = 0;
static mut CALL_COUNT: c_int = 0;
static mut CALL_ARGS: [usize; 8] = [0; 8];
static mut CALL_ARGC: c_int = 0;
static mut CALL_STR: [u8; 64] = [0; 64];
static mut SHOP_NAME: [u8; 64] = [0; 64];
static mut SUMMON_SPELL: c_int = 0;
static mut KNOCK_MS: c_int = 0;
static mut GOLD_AMOUNT: c_int = 0;
static mut BAG_COUNT: c_int = 0;
static mut BAG_ITEM: [u8; 48] = *b"Health Tonic\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0";
static mut FIREWALL_COUNT: c_int = 0;
static mut FIREWALL_BY_SUMMON: c_int = 0;
static mut FIREWALL_START: f32 = 6.0;
static mut HIT_TARGET: *mut u8 = core::ptr::null_mut();
static mut HIT_SPELL: c_int = 0;
static mut HIT_POWER: f32 = 0.0;
static mut EXIT_ENTRY: c_int = 0;
static mut JOIN_NAME: [u8; 32] = [0; 32];
static mut JOIN_LEVEL: c_int = 0;
static mut JOIN_XP_ONLY: bool = false;
static mut TALK_TARGET: *mut u8 = core::ptr::null_mut();
static mut OPEN_TARGET: *mut u8 = core::ptr::null_mut();
static mut USE_NAME: [u8; 96] = [0; 96];
static IDENT: [f32; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];

const VA_ITEM_CREATE_BY_NAME: u32 = 0x44b320;
const VA_ITEM_OBJ_SPAWN: u32 = 0x46a1b0;
const VA_CONTAINER_OBJ_CREATE: u32 = 0x4897f0;
const VA_CONTAINER_ADD_ITEM: u32 = 0x46aa30;
const VA_SPELL_PLACE_GROUND_EFFECT: u32 = 0x47e100;
const VA_GET_HIT_BY_SPELL: u32 = 0x45dea0;

unsafe fn cur_character() -> *mut u8 {
    gp(G_CUR_CHARACTER)
}
#[inline(always)]
unsafe fn elem(arr: *const u8, stride_field: usize, k: usize) -> *mut u8 {
    (arr as *mut u8).add(k * v(stride_field) as usize)
}
unsafe fn door(k: usize) -> *mut u8 {
    elem(gp(G_DOORS), S_DOOR, k)
}
unsafe fn lobj_at(k: usize) -> *mut u8 {
    elem(gp(G_LOBJS), S_LOBJ, k)
}

extern "C" fn teleport_body(_: *mut c_void) {
    unsafe { harness_teleport(TP_POS.as_ptr(), TP_LAYER) }
}

// ---- doors ----
/// The middle of door i's navigation door edges (or its level object's position), as agent.cpp's door_pos.
unsafe fn door_pos(i: c_int, p: &mut [f32; 3]) -> c_int {
    let dr = door(i as usize);
    let lo = lobj_at(ri(dr, DR_LOBJ_INDEX) as usize);
    let mut n = 0;
    let mut sx = 0.0f32;
    let mut sz = 0.0f32;
    let edges = gp(G_PF_EDGES);
    let cnt = gi(G_PF_EDGE_COUNT);
    let mut k = 0;
    while !edges.is_null() && k < cnt {
        let e = elem(edges, S_PF_EDGE, k as usize);
        k += 1;
        if (ru(e, PE_FLAGS) & v(K_PF_EDGE_DOOR) as u32) == 0 || ru(e, PE_DOOR) != (i as u8) as u32 {
            continue;
        }
        let a = rp(e, PE_A) as *const f32;
        let b = rp(e, PE_B) as *const f32;
        sx = (w(sx) + (w(*a) + w(*b)) * 0.5) as f32;
        sz = (w(sz) + (w(*a.add(1)) + w(*b.add(1))) * 0.5) as f32;
        n += 1;
    }
    let lp = fptr(lo, LO_POS);
    p[0] = if n != 0 { (w(sx) / n as f64) as f32 } else { *lp };
    p[2] = if n != 0 { (w(sz) / n as f64) as f32 } else { *lp.add(2) };
    p[1] = if n != 0 && ri(dr, DR_NAMED_PATH) >= 0 { *fptr(dr, DR_FLOOR_POINT).add(1) } else { *lp.add(1) };
    n
}
unsafe fn door_name(i: c_int) -> *const c_char {
    let names = rp(ga(G_LEVEL_S3D), S3D_DOOR_NAMES);
    let nd = gi(G_NUM_DOORS);
    let mut k = 0;
    while !names.is_null() && k < nd {
        let e = elem(names, S_DOOR_NAME, k as usize);
        if ri(e, DN_DOOR) == i {
            let nm = rs(e, DN_NAME);
            return if !nm.is_null() && *nm != 0 { nm } else { cs!("-") };
        }
        k += 1;
    }
    cs!("-")
}
#[repr(C)]
#[derive(Clone, Copy)]
struct DoorSort {
    index: c_int,
    d: f32,
}
unsafe extern "C" fn door_sort_cmp(a: *const c_void, b: *const c_void) -> c_int {
    let x = (*(a as *const DoorSort)).d;
    let y = (*(b as *const DoorSort)).d;
    if x < y {
        -1
    } else {
        (x > y) as c_int
    }
}
static mut DOOR_LIST: [DoorSort; 256] = [DoorSort { index: 0, d: 0.0 }; 256];

unsafe extern "C" fn doors_body(_: *mut c_void) {
    let me = cur_character();
    let mut nd = gi(G_NUM_DOORS);
    if gp(G_DOORS).is_null() || gp(G_LOBJS).is_null() || nd <= 0 {
        out!("doors: none (no level loaded or no door records)");
        return;
    }
    if nd > 256 {
        nd = 256;
    }
    let mut n = 0usize;
    let (mx, mz) = if me.is_null() { (0.0f32, 0.0f32) } else { (*fptr(me, CH_POS), *fptr(me, CH_POS).add(2)) };
    for i in 0..nd {
        let mut p = [0.0f32; 3];
        door_pos(i, &mut p);
        let arg = ((w(p[0]) - w(mx)) * (w(p[0]) - w(mx)) + (w(p[2]) - w(mz)) * (w(p[2]) - w(mz))) as f32;
        let dd = sqrtf(arg);
        if dd <= DOORS_RADIUS {
            DOOR_LIST[n] = DoorSort { index: i, d: dd };
            n += 1;
        }
    }
    qsort(DOOR_LIST.as_mut_ptr() as *mut c_void, n, core::mem::size_of::<DoorSort>(), door_sort_cmp);
    let mut j = 0;
    while j < n && j < 40 {
        let i = DOOR_LIST[j].index;
        let dr = door(i as usize);
        let lo = lobj_at(ri(dr, DR_LOBJ_INDEX) as usize);
        let mut p = [0.0f32; 3];
        let ne = door_pos(i, &mut p);
        let open = harness_door_is_open(dr, 0.4) != 0;
        let state = ru(dr, DR_STATE);
        let (moving, opening) = (state & 1 != 0, state & 2 != 0);
        let lname = rs(lo, LO_NAME);
        let layer0 = load(at(lo, LO_LAYERS), LO_LAYERS) as c_int;
        let dy = if me.is_null() { 0.0 } else { w(p[1]) - w(*fptr(me, CH_POS).add(1)) };
        out!("door %d lobj %d %s pos %.2f %.2f %.2f layer %d %s%s edges %d dist %.1f dy %.1f lock %.0f name %s", i,
             ri(dr, DR_LOBJ_INDEX), if lname.is_null() { cs!("?") } else { lname }, p[0] as f64, p[1] as f64,
             p[2] as f64, layer0, if open { cs!("open") } else { cs!("closed") },
             if moving { if opening { cs!(" opening") } else { cs!(" closing") } } else { cs!("") }, ne,
             DOOR_LIST[j].d as f64, dy, rf(dr, DR_LOCK) as f64, door_name(i));
        j += 1;
    }
    if n == 0 {
        out!("doors: none within %.1f (%d in the level)", DOORS_RADIUS as f64, nd);
    }
}

unsafe extern "C" fn dooropen_body(_: *mut c_void) {
    let nd = gi(G_NUM_DOORS);
    if gp(G_DOORS).is_null() || gp(G_LOBJS).is_null() || DOOR_INDEX < 0 || DOOR_INDEX >= nd {
        out!("dooropen %d: no such door (%d in the level)", DOOR_INDEX, nd);
        return;
    }
    let lo = lobj_at(ri(door(DOOR_INDEX as usize), DR_LOBJ_INDEX) as usize);
    if DOOR_OPEN_WANT != 0 {
        let r = harness_door_set_open(lo) != 0;
        out!("dooropen %d 1: door_set_open %s", DOOR_INDEX, if r { cs!("true") } else { cs!("false") });
    } else {
        harness_door_set_closed(lo);
        out!("dooropen %d 0: door_set_closed called", DOOR_INDEX);
    }
}

// ---- game-thread bodies ----
unsafe extern "C" fn change_level(_: *mut c_void) {
    hlog!("agent: game_change_level(%s, %s)", LEVEL_NAME.as_ptr(), LEVEL_SCRIPT.as_ptr());
    harness_change_level(LEVEL_NAME.as_ptr() as *const c_char, LEVEL_SCRIPT.as_ptr() as *const c_char);
}

unsafe extern "C" fn loadsave_body(_: *mut c_void) {
    let mut lname = [0 as c_char; 0x80];
    let mut sname = [0 as c_char; 0x20];
    let mut desc = [0 as c_char; 0x100];
    let file = LOAD_FILE.as_ptr() as *const c_char;
    if harness_read_info(file, lname.as_mut_ptr(), sname.as_mut_ptr(), desc.as_mut_ptr()) == 0 {
        out!("loadsave %s: cannot read its header", file);
        return;
    }
    let level = harness_level_script_find(lname.as_ptr());
    let script = if level >= 0 { harness_level_script_find_index(level, sname.as_ptr()) } else { -1 };
    if script < 0 {
        out!("loadsave %s: unknown level %s / script %s", file, lname.as_ptr(), sname.as_ptr());
        return;
    }
    harness_epoch();
    if gi(G_EXP_VIRTUAL) != 0 {
        let (mut cx, mut cy) = (0, 0);
        harness_get_cursor(&mut cx, &mut cy);
        harness_set_cursor(cx, cy);
    }
    harness_set_pending_load(file);
    let li = elem(ga(G_LS_TABLE), S_LS_INFO, level as usize);
    let st = *(ga(G_CONVERSATION_SAVE_TABLE) as *const *const c_char).add(((level * 7 + script) * 4) as usize);
    harness_change_level(rs(li, LS_NAME), st);
    out!("loadsave %s: level %s script %s (%.200s), epoch %d", file, lname.as_ptr(), sname.as_ptr(), desc.as_ptr(),
         gi(G_EXP_EPOCHS));
}

unsafe extern "C" fn call0_body(_: *mut c_void) {
    let li = ga(G_LEVEL_INFO);
    let fname = at(li, LI_FILENAME);
    let fsize = d(LI_FILENAME).size as usize;
    let n = fsize * 3;
    let mut saved = [0u8; 1024];
    if n > saved.len() {
        return;
    }
    core::ptr::copy_nonoverlapping(fname, saved.as_mut_ptr(), n);
    let f = sum_va(CALL_ADDR);
    let mut i = 0;
    while !f.is_null() && i < CALL_COUNT {
        let g: extern "C" fn() = core::mem::transmute(f);
        g();
        hlog!("agent: call0 %06X #%d: level %s script %s", CALL_ADDR, i + 1, fname, fname.add(fsize));
        i += 1;
    }
    core::ptr::copy_nonoverlapping(saved.as_ptr(), fname, n);
}

unsafe extern "C" fn calli_body(_: *mut c_void) {
    let f = sum_va(CALL_ADDR);
    if !f.is_null() {
        let g: extern "C" fn(usize, usize) -> usize = core::mem::transmute(f);
        let r = g(CALL_ARGS[0], CALL_ARGS[1]);
        hlog!("agent: calli %06X(0x%I64X, 0x%I64X) = 0x%I64X", CALL_ADDR, CALL_ARGS[0] as u64, CALL_ARGS[1] as u64,
              r as u64);
    }
}

unsafe extern "C" fn callstr_body(_: *mut c_void) {
    let f = sum_va(CALL_ADDR);
    if !f.is_null() {
        let g: extern "C" fn(*const c_char, usize, usize) -> usize = core::mem::transmute(f);
        let r = g(CALL_STR.as_ptr() as *const c_char, CALL_ARGS[0], CALL_ARGS[1]);
        hlog!("agent: callstr %06X(\"%s\", 0x%I64X, 0x%I64X) = 0x%I64X", CALL_ADDR, CALL_STR.as_ptr(),
              CALL_ARGS[0] as u64, CALL_ARGS[1] as u64, r as u64);
    }
}

unsafe extern "C" fn callt_body(_: *mut c_void) {
    let f = sum_va(CALL_ADDR);
    if f.is_null() {
        return;
    }
    let t = CALL_ARGS[7];
    let a = CALL_ARGS;
    type W = usize;
    let r: W = match CALL_ARGC {
        0 => core::mem::transmute::<_, extern "C" fn(W) -> W>(f)(t),
        1 => core::mem::transmute::<_, extern "C" fn(W, W) -> W>(f)(t, a[0]),
        2 => core::mem::transmute::<_, extern "C" fn(W, W, W) -> W>(f)(t, a[0], a[1]),
        3 => core::mem::transmute::<_, extern "C" fn(W, W, W, W) -> W>(f)(t, a[0], a[1], a[2]),
        4 => core::mem::transmute::<_, extern "C" fn(W, W, W, W, W) -> W>(f)(t, a[0], a[1], a[2], a[3]),
        5 => core::mem::transmute::<_, extern "C" fn(W, W, W, W, W, W) -> W>(f)(t, a[0], a[1], a[2], a[3], a[4]),
        _ => core::mem::transmute::<_, extern "C" fn(W, W, W, W, W, W, W) -> W>(f)(t, a[0], a[1], a[2], a[3], a[4], a[5]),
    };
    hlog!("agent: callt %06X(this 0x%I64X, %d args) = 0x%I64X", CALL_ADDR, t as u64, CALL_ARGC, r as u64);
}

unsafe extern "C" fn savenow_body(_: *mut c_void) {
    if sum_va(0x427100).is_null() || sum_va(0x4d8390).is_null() || sum_va(0x25461a0).is_null()
        || sum_va(0x4d1c40).is_null() || sum_va(0x2493a38).is_null()
    {
        hlog!("agent: savenow: not in the address table");
        return;
    }
    core::mem::transmute::<_, extern "C" fn()>(sum_va(0x427100))();
    core::mem::transmute::<_, extern "C" fn(*mut c_void)>(sum_va(0x4d8390))(sum_va(0x25461a0));
    let r = core::mem::transmute::<_, extern "C" fn(*mut c_void, *const c_char, c_int, *const c_char) -> c_int>(
        sum_va(0x4d1c40))(sum_va(0x2493a38), cs!("quicksave.sav"), 0, cs!("Quick save"));
    hlog!("agent: savenow: %s", if r != 0 { cs!("quicksave.sav written") } else { cs!("write failed") });
}

static mut MOD_FILE: [u8; 64] = [0; 64];
unsafe extern "C" fn mod_file_body(_: *mut c_void) {
    let file = core::ffi::CStr::from_ptr(&raw const MOD_FILE as *const c_char);
    if file == c"reread" {
        crate::mods::game::reread();
    }
    let owner = crate::settings::ini::z(crate::mods::game::owner_of(file).unwrap_or("the game").as_bytes());
    hlog!("agent: modfile %s: from %s", file.as_ptr(), owner.as_ptr() as *const c_char);
}

static mut SETTINGS_PAGE: [u8; 16] = [0; 16];
unsafe extern "C" fn settings_page_body(_: *mut c_void) {
    use crate::settings::game_page;
    let what = core::ffi::CStr::from_ptr(&raw const SETTINGS_PAGE as *const c_char).to_bytes();
    if what.eq_ignore_ascii_case(b"old") {
        game_page::old_options();
    } else if what.eq_ignore_ascii_case(b"fit") {
        let t = crate::settings::ini::z(game_page::fit().as_bytes());
        hlog!("agent: settingspage %s", t.as_ptr() as *const c_char);
    } else {
        game_page::show(what);
    }
}

static mut APPLY_TEXT: [u8; 512] = [0; 512];
static mut APPLY_ARGS: [*mut c_char; 12] = [core::ptr::null_mut(); 12];
static mut APPLY_ARGC: usize = 0;
/// applysetting: settings/live.rs's apply, for tests. "applysetting" alone shows what is in use, "applysetting fail N" makes the next N new
/// Vulkan swapchains fail; "-" is an empty value.
unsafe extern "C" fn apply_setting_body(_: *mut c_void) {
    use crate::settings::{ini, live};
    let words: alloc::vec::Vec<&str> =
        (1..APPLY_ARGC).map(|i| core::ffi::CStr::from_ptr(APPLY_ARGS[i]).to_str().unwrap_or("?")).map(|w| if w == "-" { "" } else { w }).collect();
    let r = if words.len() == 2 && words[0] == "fail" {
        live::fail_next(ini::atoi(words[1].as_bytes()));
        Ok(())
    } else {
        let pairs: alloc::vec::Vec<(&str, &str)> = words.chunks_exact(2).map(|p| (p[0], p[1])).collect();
        match pairs.iter().find(|p| !live::can_apply(p.0)) {
            Some(p) => Err(alloc::format!("{} is not live", p.0)),
            None => live::apply(&pairs),
        }
    };
    let t = match r {
        Ok(()) => alloc::format!("ok | {}", live::describe()),
        Err(e) => alloc::format!("FAILED: {} | {}", e, live::describe()),
    };
    let z = ini::z(t.as_bytes());
    lstrcpyn(APPLY_TEXT.as_mut_ptr() as *mut c_char, z.as_ptr() as *const c_char, 512);
}

unsafe extern "C" fn shop_body(_: *mut c_void) {
    let name = SHOP_NAME.as_ptr() as *const c_char;
    let npc = harness_find_character(name);
    if npc.is_null() {
        hlog!("agent: shop %s: no such NPC", name);
        return;
    }
    hlog!("agent: shop %s: %s", name, if harness_is_shopkeeper(npc) != 0 { cs!("a shopkeeper") } else { cs!("not a shopkeeper") });
    harness_shop_open(npc);
}

extern "C" {
    /// 0x7592c0 summon_mempool: the active summon's data, or a running cutscene's script animations.
    static summon_mempool: crate::path_assets::Mempool;
}

unsafe extern "C" fn summon_body(_: *mut c_void) {
    let c = cur_character();
    if c.is_null() {
        hlog!("agent: summon: no character");
        return;
    }
    let mut pos = [0.0f32; 3];
    core::ptr::copy_nonoverlapping(fptr(c, CH_POS), pos.as_mut_ptr(), 3);
    pos[0] = (w(pos[0]) + 2.0) as f32;
    harness_summon(c, pos.as_ptr(), ri(c, CH_LAYER), SUMMON_SPELL);
    hlog!("agent: summon spell %d at %.2f %.2f %.2f layer %d: cur_summon %p", SUMMON_SPELL, pos[0] as f64,
          pos[1] as f64, pos[2] as f64, ri(c, CH_LAYER), gp(G_CUR_SUMMON));
}

unsafe extern "C" fn knock_body(_: *mut c_void) {
    let c = cur_character();
    if c.is_null() {
        hlog!("agent: knock: no character");
        return;
    }
    let r = harness_knock(c, KNOCK_MS);
    hlog!("agent: knock %d ms: result %d", KNOCK_MS, r);
}

type CreateFn = extern "C" fn(*const c_char) -> *mut c_void;
type SpawnFn = extern "C" fn(*mut c_void, *const f32, *const f32, c_int, c_int, c_int) -> *mut c_void;

unsafe extern "C" fn goldpile_body(_: *mut c_void) {
    let c = cur_character();
    let create = sum_va(VA_ITEM_CREATE_BY_NAME);
    let spawn = sum_va(VA_ITEM_OBJ_SPAWN);
    let item = if !c.is_null() && !create.is_null() && !spawn.is_null() {
        core::mem::transmute::<_, CreateFn>(create)(cs!("Gold"))
    } else {
        core::ptr::null_mut()
    };
    if item.is_null() {
        hlog!("agent: goldpile: no character or no Gold item");
        return;
    }
    let mut pos = [0.0f32; 3];
    core::ptr::copy_nonoverlapping(fptr(c, CH_POS), pos.as_mut_ptr(), 3);
    pos[0] = (w(pos[0]) + 2.0) as f32;
    let obj = core::mem::transmute::<_, SpawnFn>(spawn)(item, pos.as_ptr(), IDENT.as_ptr(), GOLD_AMOUNT, -1, -1);
    hlog!("agent: goldpile %d: object %p", GOLD_AMOUNT, obj);
}

unsafe extern "C" fn bag_body(_: *mut c_void) {
    let c = cur_character();
    let create = sum_va(VA_ITEM_CREATE_BY_NAME);
    let spawn = sum_va(VA_ITEM_OBJ_SPAWN);
    let make = sum_va(VA_CONTAINER_OBJ_CREATE);
    let add = sum_va(VA_CONTAINER_ADD_ITEM);
    if c.is_null() || create.is_null() || spawn.is_null() || make.is_null() || add.is_null() {
        hlog!("agent: bag: no character or no address");
        return;
    }
    let mut pos = [0.0f32; 3];
    core::ptr::copy_nonoverlapping(fptr(c, CH_POS), pos.as_mut_ptr(), 3);
    pos[0] = (w(pos[0]) + 2.0) as f32;
    let bag = core::mem::transmute::<_, extern "C" fn(*const f32, f32) -> *mut c_void>(make)(pos.as_ptr(), 0.0);
    let mut n = 0;
    while !bag.is_null() && n < BAG_COUNT {
        let item = core::mem::transmute::<_, CreateFn>(create)(BAG_ITEM.as_ptr() as *const c_char);
        let obj = if !item.is_null() {
            core::mem::transmute::<_, SpawnFn>(spawn)(item, pos.as_ptr(), IDENT.as_ptr(), 1, -1, -1)
        } else {
            core::ptr::null_mut()
        };
        if obj.is_null() {
            break;
        }
        core::mem::transmute::<_, extern "C" fn(*mut c_void, *mut c_void)>(add)(bag, obj);
        n += 1;
    }
    hlog!("agent: bag of %d x %s: container %p", n, BAG_ITEM.as_ptr(), bag);
}

unsafe extern "C" fn firewall_body(_: *mut c_void) {
    let c = cur_character();
    let caster = if FIREWALL_BY_SUMMON != 0 { gp(G_CUR_SUMMON) } else { c };
    let place = sum_va(VA_SPELL_PLACE_GROUND_EFFECT);
    if c.is_null() || caster.is_null() || place.is_null() {
        hlog!("agent: firewall: no character, summon or address");
        return;
    }
    let mut made = 0;
    for i in 0..FIREWALL_COUNT {
        let mut pos = [0.0f32; 3];
        core::ptr::copy_nonoverlapping(fptr(c, CH_POS), pos.as_mut_ptr(), 3);
        pos[0] = (w(pos[0]) + (w(FIREWALL_START) + 3.0 * w(i as f32))) as f32;
        let h = core::mem::transmute::<_, extern "C" fn(c_int, c_int, *const f32, c_int, *const f32) -> c_int>(place)(
            0x1d, ri(caster, CH_HANDLE), pos.as_ptr(), ri(c, CH_LAYER), IDENT.as_ptr());
        if h != -1 {
            made += 1;
        }
    }
    hlog!("agent: firewall: %d of %d areas placed", made, FIREWALL_COUNT);
}

unsafe extern "C" fn spellhit_body(_: *mut c_void) {
    let c = cur_character();
    let f = sum_va(VA_GET_HIT_BY_SPELL);
    if c.is_null() || HIT_TARGET.is_null() || f.is_null() {
        hlog!("agent: spellhit: no character, target or address");
        return;
    }
    type HitFn = extern "C" fn(*mut c_void, c_int, c_int, *mut c_void, *mut c_void, c_int, *mut c_void, f32, c_int);
    let n = core::ptr::null_mut();
    core::mem::transmute::<_, HitFn>(f)(HIT_TARGET as *mut c_void, HIT_SPELL, ri(c, CH_HANDLE), n, n, 6, n, HIT_POWER, 0);
    hlog!("agent: spellhit %p spell 0x%x power %.1f", HIT_TARGET, HIT_SPELL, HIT_POWER as f64);
}

#[repr(C)]
struct NpcRequest {
    frac: f32,
    name: [u8; 64],
}
unsafe extern "C" fn npc_body(arg: *mut c_void) {
    let r = arg as *mut NpcRequest;
    let name = (*r).name.as_ptr() as *const c_char;
    let npc = harness_find_character(name);
    if npc.is_null() {
        hlog!("agent: npc %s: no such character", name);
    } else if (*r).frac < 0.0 {
        if ri(npc, CH_TYPE) == 4 {
            store(at(npc, CH_TYPE), CH_TYPE, 5);
        }
        harness_add_hp(npc, -1000000.0);
        let (hidden, dead) = (v(K_CF_HIDDEN) as u32, v(K_CF_DEAD) as u32);
        if (ru(npc, CH_FLAGS) & (hidden | dead)) == hidden {
            store(at(npc, CH_CUR_ANIM), CH_CUR_ANIM, -1);
        }
        hlog!("agent: npckill %s: hp %.0f, flags %08X", name, rf(npc, CH_HP) as f64, ru(npc, CH_FLAGS));
    } else {
        let want = (w((*r).frac) * w(rf(npc, CH_BASE_MAX_HP))) as f32;
        if want < rf(npc, CH_HP) {
            harness_add_hp(npc, (w(want) - w(rf(npc, CH_HP))) as f32);
        }
        hlog!("agent: npchp %s %.2f: hp %.0f of %.0f", name, (*r).frac as f64, rf(npc, CH_HP) as f64,
              rf(npc, CH_BASE_MAX_HP) as f64);
    }
    free(r as *mut c_void);
}

unsafe extern "C" fn exitto_body(_: *mut c_void) {
    let li = ga(G_LEVEL_INFO);
    lstrcpyn(at(li, LI_PREV_FILENAME) as *mut c_char, at(li, LI_FILENAME) as *const c_char,
             d(LI_PREV_FILENAME).size as usize);
    lstrcpyn(at(li, LI_FILENAME) as *mut c_char, LEVEL_NAME.as_ptr() as *const c_char, d(LI_FILENAME).size as usize);
    lstrcpyn(at(li, LI_SCRIPT_NAME) as *mut c_char, LEVEL_SCRIPT.as_ptr() as *const c_char,
             d(LI_SCRIPT_NAME).size as usize);
    store(at(li, LI_ENTRY_POINT), LI_ENTRY_POINT, EXIT_ENTRY as i64);
    harness_set_state(4);
    hlog!("agent: exitto %s %s entry %d", LEVEL_NAME.as_ptr(), LEVEL_SCRIPT.as_ptr(), EXIT_ENTRY);
}

unsafe extern "C" fn join_body(_: *mut c_void) {
    let name = JOIN_NAME.as_ptr() as *const c_char;
    let c = harness_join(name, if JOIN_XP_ONLY { 1 } else { JOIN_LEVEL });
    if c.is_null() {
        hlog!("agent: join %s: party_member_join returned NULL (unknown name, a load pending, or no Player record free)",
              name);
        return;
    }
    if JOIN_XP_ONLY {
        let want = harness_xp_for_level(JOIN_LEVEL);
        if want > ri(c, CH_XP) {
            harness_add_xp(c, want - ri(c, CH_XP));
        }
    }
    hlog!("agent: %s %s: level %d, xp %d, HP %.0f, AP %d", if JOIN_XP_ONLY { cs!("xpto") } else { cs!("join") }, name,
          ri(c, CH_LEVEL), ri(c, CH_XP), rf(c, CH_HP) as f64, ri(c, CH_AP));
}

unsafe extern "C" fn talkto_body(_: *mut c_void) {
    harness_talk_to(TALK_TARGET);
}
unsafe extern "C" fn open_body(_: *mut c_void) {
    harness_open_container(OPEN_TARGET);
}

unsafe extern "C" fn useitem_body(_: *mut c_void) {
    let un = USE_NAME.as_mut_ptr();
    let mut target: *mut u8 = core::ptr::null_mut();
    let mut at_point = false;
    let mut k = 0;
    while *un.add(k) != 0 {
        if *un.add(k) == b'@' {
            target = un.add(k);
            break;
        }
        k += 1;
    }
    if !target.is_null() {
        *target = 0;
        target = target.add(1);
        if *target == b'@' {
            at_point = true;
            target = target.add(1);
        }
        if *target == 0 {
            target = core::ptr::null_mut();
        }
    }
    let ch = cur_character();
    let mut entry: *mut u8 = core::ptr::null_mut();
    let inv = ga(G_PARTY_INV);
    let cnt = gi(G_PARTY_INV_COUNT);
    let mut i = 0;
    while i < cnt && entry.is_null() {
        let e = elem(inv, S_PARTY_INV, i as usize);
        let it = rp(e, PI_ITEM);
        if !it.is_null() {
            let ty = rp(it, II_TYPE);
            if !ty.is_null() {
                let nm = rs(ty, IT_NAME);
                if !nm.is_null() && _stricmp(nm, un as *const c_char) == 0 {
                    entry = e;
                }
            }
        }
        i += 1;
    }
    let tc = if !target.is_null() { harness_find_character(target as *const c_char) } else { ch };
    if ch.is_null() || entry.is_null() || tc.is_null() {
        hlog!("agent: useitem %s: %s", un, if ch.is_null() { cs!("no character") } else if entry.is_null() {
            cs!("not in the party inventory") } else { cs!("no such target") });
        return;
    }
    let item = rp(entry, PI_ITEM);
    let count = ri(entry, PI_COUNT);
    let charges = ri(item, II_CHARGES);
    let mut point = [0.0f32; 3];
    core::ptr::copy_nonoverlapping(fptr(tc, CH_POS), point.as_mut_ptr(), 3);
    let ok = if at_point {
        harness_use_item(ch, entry, -1, point.as_ptr(), ri(tc, CH_LAYER))
    } else {
        harness_use_item(ch, entry, ri(tc, CH_HANDLE), core::ptr::null(), -1)
    };
    let (mut after, mut ch_after) = (-1, -1);
    for i in 0..gi(G_PARTY_INV_COUNT).max(0) {
        let e = elem(inv, S_PARTY_INV, i as usize);
        if rp(e, PI_ITEM) == item {
            after = ri(e, PI_COUNT);
            ch_after = ri(item, II_CHARGES);
        }
    }
    hlog!("agent: useitem %s: used %d, count %d -> %d, charges %d -> %d", un, (ok != 0) as c_int, count, after, charges,
          ch_after);
}

/// join_words: argv[from..argc] with single spaces, cut to size - 1 (strncat).
unsafe fn join_words(dst: *mut u8, size: usize, argv: &[*mut c_char], from: usize) {
    let mut len = 0usize;
    *dst = 0;
    for i in from..argv.len() {
        if i > from && len + 1 < size {
            *dst.add(len) = b' ';
            len += 1;
            *dst.add(len) = 0;
        }
        let s = argv[i] as *const u8;
        let mut k = 0;
        while *s.add(k) != 0 && len + 1 < size {
            *dst.add(len) = *s.add(k);
            len += 1;
            k += 1;
        }
        *dst.add(len) = 0;
    }
}

unsafe fn button_of(s: *const c_char) -> c_int {
    if s.is_null() || *s == 0 || ieq(s, cs!("left")) {
        return 0;
    }
    if ieq(s, cs!("right")) {
        return 1;
    }
    if ieq(s, cs!("middle")) {
        return 2;
    }
    atoi(s)
}

unsafe fn move_to(x: c_int, y: c_int) {
    harness_set_cursor(x.wrapping_mul(2), y.wrapping_mul(2));
}

unsafe fn tilde_to_space(p: *mut u8) {
    let mut k = 0;
    while *p.add(k) != 0 {
        if *p.add(k) == b'~' {
            *p.add(k) = b' ';
        }
        k += 1;
    }
}

/// strtok(line, " \t\r\n") into at most 12 words, in place.
unsafe fn tokenize(line: *mut u8, argv: &mut [*mut c_char; 12]) -> usize {
    let is_delim = |c: u8| c == b' ' || c == b'\t' || c == b'\r' || c == b'\n';
    let mut argc = 0;
    let mut p = line;
    loop {
        while *p != 0 && is_delim(*p) {
            p = p.add(1);
        }
        if *p == 0 {
            break;
        }
        let start = p;
        while *p != 0 && !is_delim(*p) {
            p = p.add(1);
        }
        let more = *p != 0;
        if more {
            *p = 0;
            p = p.add(1);
        }
        if argc == 12 {
            break; // (strtok's 13th call, made by the C++ loop, ends the word; nothing else)
        }
        argv[argc] = start as *mut c_char;
        argc += 1;
        if !more {
            break;
        }
    }
    argc
}

unsafe fn map_vk(code: c_int) -> u32 {
    MapVirtualKeyA(((code & 0x7f) | if code & 0x80 != 0 { 0xe000 } else { 0 }) as u32, 3)
}
unsafe fn key_lparam(code: c_int) -> isize {
    1 | (((code & 0x7f) as isize) << 16) | if code & 0x80 != 0 { 0x0100_0000 } else { 0 }
}

/// One command line (agent.cpp's run_line).
pub unsafe fn run_line(line: *mut u8) {
    let mut argv: [*mut c_char; 12] = [core::ptr::null_mut(); 12];
    let argc = tokenize(line, &mut argv);
    if argc == 0 || *argv[0] == b'#' as c_char {
        return;
    }
    super::count(super::C_COMMANDS);
    let c = argv[0] as *const c_char;
    let a = |i: usize| argv[i] as *const c_char;
    let is = |s: *const c_char| ieq(c, s);
    if is(cs!("key")) || is(cs!("keydown")) || is(cs!("keyup")) {
        let code = if argc > 1 { harness_key_parse(a(1)) } else { -1 };
        if !(0..256).contains(&code) {
            out!("%s: unknown key", c);
            return;
        }
        if is(cs!("keyup")) {
            harness_key_mark_raw(code, 0);
        } else {
            harness_key_mark_raw(code, 1);
            if is(cs!("key")) {
                Sleep(if argc > 2 { atoi(a(2)) as u32 } else { 80 });
                harness_key_mark_raw(code, 0);
            }
        }
        out!("%s %s: ok", c, a(1));
    } else if (is(cs!("postkeydown")) || is(cs!("postkeyup"))) && argc > 1 {
        let code = harness_key_parse(a(1));
        let wnd = harness_main_wnd();
        if !(0..256).contains(&code) || wnd.is_null() {
            out!("%s: unknown key or no window", c);
            return;
        }
        let vk = map_vk(code);
        let mut lp = key_lparam(code);
        let down = is(cs!("postkeydown"));
        let msg = if down { WM_KEYDOWN } else { WM_KEYUP };
        if !down {
            lp |= 0xC000_0000;
        }
        if on_game_thread() {
            SendMessageA(wnd, msg, vk as usize, lp);
        } else {
            PostMessageA(wnd, msg, vk as usize, lp);
        }
        out!("%s %s: ok (vk 0x%02X)", c, a(1), vk);
    } else if is(cs!("postkey")) && argc > 1 {
        let code = harness_key_parse(a(1));
        let wnd = harness_main_wnd();
        if !(0..256).contains(&code) || wnd.is_null() {
            out!("postkey: unknown key or no window");
            return;
        }
        let vk = map_vk(code);
        let lp = key_lparam(code);
        PostMessageA(wnd, WM_KEYDOWN, vk as usize, lp);
        Sleep(if argc > 2 { atoi(a(2)) as u32 } else { 80 });
        PostMessageA(wnd, WM_KEYUP, vk as usize, lp | 0xC000_0000);
        out!("postkey %s: ok (vk 0x%02X)", a(1), vk);
    } else if is(cs!("postmsg")) && argc >= 4 {
        let msg = strtoul(a(1), core::ptr::null_mut(), 16);
        PostMessageA(harness_main_wnd(), msg, strtoul(a(2), core::ptr::null_mut(), 16) as usize,
                     strtoul(a(3), core::ptr::null_mut(), 16) as isize);
        out!("postmsg 0x%X: ok", msg);
    } else if is(cs!("move")) && argc >= 3 {
        move_to(atoi(a(1)), atoi(a(2)));
        out!("move: ok");
    } else if is(cs!("click")) {
        let mut ai = 1usize;
        let mut b = 0;
        if argc > 1 && (*a(1) < b'0' as c_char || *a(1) > b'9' as c_char) {
            b = button_of(a(1));
            ai = 2;
        }
        if argc >= ai + 2 {
            move_to(atoi(a(ai)), atoi(a(ai + 1)));
            Sleep(60);
            ai += 2;
        }
        harness_mouse_mark_button(b, 1);
        Sleep(if argc > ai { atoi(a(ai)) as u32 } else { 80 });
        harness_mouse_mark_button(b, 0);
        out!("click: ok");
    } else if (is(cs!("down")) || is(cs!("up"))) && argc >= 2 {
        harness_mouse_mark_button(button_of(a(1)), is(cs!("down")) as c_int);
        out!("%s: ok", c);
    } else if is(cs!("drag")) && argc >= 5 {
        let (x0, y0, x1, y1) = (atoi(a(1)), atoi(a(2)), atoi(a(3)), atoi(a(4)));
        move_to(x0, y0);
        Sleep(60);
        harness_mouse_mark_button(0, 1);
        Sleep(80);
        for i in 1..=10 {
            move_to(x0 + (x1 - x0) * i / 10, y0 + (y1 - y0) * i / 10);
            Sleep(30);
        }
        Sleep(60);
        harness_mouse_mark_button(0, 0);
        out!("drag: ok");
    } else if is(cs!("pad")) && argc >= 6 {
        if on_game_thread() {
            out!("pad: not in frame mode (the synthetic pad is timed by the wall clock)");
            return;
        }
        let ms = if argc > 6 { atoi(a(6)) as u32 } else { 100 };
        ExpControllerSetSynthetic(atoi(a(1)), atoi(a(2)), atoi(a(3)), atoi(a(4)), strtoul(a(5), core::ptr::null_mut(), 16),
                                  ms);
        Sleep(ms);
        let mut i = 0;
        while i < 100 && ExpControllerSyntheticDone() == 0 {
            Sleep(10);
            i += 1;
        }
        let (mut cx, mut cy) = (0, 0);
        harness_get_cursor(&mut cx, &mut cy);
        if ExpControllerSyntheticDone() != 0 {
            out!("pad: ok (cursor %d,%d)", cx / 2, cy / 2);
        } else {
            out!("pad: not released after 1 s (is the game drawing?) (cursor %d,%d)", cx / 2, cy / 2);
        }
    } else if is(cs!("wait")) && argc >= 2 {
        Sleep(atoi(a(1)) as u32);
    } else if (is(cs!("capture")) || is(cs!("capturefull"))) && argc >= 2 {
        let mut path = [0u8; MAX_PATH];
        let mut file = [0u8; MAX_PATH];
        snprintf_ms!(file.as_mut_ptr() as *mut c_char, MAX_PATH, cs!("%s.bmp"), a(1));
        file[MAX_PATH - 1] = 0;
        path_of(&mut path, file.as_ptr() as *const c_char);
        harness_request_capture(path.as_ptr() as *const c_char, is(cs!("capturefull")) as c_int);
        if on_game_thread() {
            out!("capture %s: requested (frame %d)", file.as_ptr(), gi(G_EXP_FRAME));
            return;
        }
        let mut i = 0;
        while i < 200 && harness_capture_pending() != 0 {
            Sleep(10);
            i += 1;
        }
        if harness_capture_pending() != 0 {
            out!("capture %s: timed out (is the game drawing?)", file.as_ptr());
        } else {
            out!("capture %s: ok", file.as_ptr());
        }
    } else if is(cs!("info")) {
        let (mut cx, mut cy) = (0, 0);
        harness_get_cursor(&mut cx, &mut cy);
        out!("state=%d screen=%d fps=%.1f foreground=%d cursor=%d,%d frame=%d", gi(G_STATE), gi(G_SCREEN),
             gf(G_FPS) as f64, gi(G_MAIN_WND_ACTIVE), cx / 2, cy / 2, gi(G_EXP_FRAME));
    } else if is(cs!("frame")) {
        out!("frame %d epoch %d state %d framemode %d", gi(G_EXP_FRAME), gi(G_EXP_EPOCHS), gi(G_STATE),
             gi(G_EXP_VIRTUAL));
    } else if is(cs!("loadsave")) && argc >= 2 {
        lstrcpyn(LOAD_FILE.as_mut_ptr() as *mut c_char, a(1), MAX_PATH);
        if !run_sync(loadsave_body, core::ptr::null_mut()) {
            out!("loadsave: no window");
        }
    } else if is(cs!("photo")) {
        let s = crate::settings::ini::z(crate::photo::state().as_bytes());
        out!("%s", s.as_ptr() as *const c_char);
    } else if (is(cs!("atframe")) || is(cs!("waitframes"))) && argc >= 2 {
        out!("%s: only in frame mode ([Debug] FixedFrameTime)", c);
    } else if is(cs!("peek")) && argc >= 2 {
        let va = strtoul(a(1), core::ptr::null_mut(), 16);
        let mut n = if argc > 2 { atoi(a(2)) } else { 16 };
        if n <= 0 || n > 256 {
            n = 16;
        }
        let p = harness_sum_va(va) as *const u8;
        if p.is_null() {
            out!("peek %06X: not in the address table", va);
            return;
        }
        let mut line = [0u8; 3 * 256 + 32];
        let cap = line.len();
        let mut len = snprintf_ms!(line.as_mut_ptr() as *mut c_char, cap, cs!("%06X:"), va) as isize;
        for i in 0..n as usize {
            len += snprintf_ms!(line.as_mut_ptr().offset(len) as *mut c_char, cap - len as usize, cs!(" %02X"),
                                  *p.add(i) as c_int) as isize;
        }
        out!("%s", line.as_ptr());
    } else if is(cs!("poke")) && argc >= 3 {
        let va = strtoul(a(1), core::ptr::null_mut(), 16);
        let p = harness_sum_va(va) as *mut u8;
        if p.is_null() {
            out!("poke %06X: not in the address table", va);
            return;
        }
        let old = *p;
        *p = strtoul(a(2), core::ptr::null_mut(), 16) as u8;
        out!("poke %06X: %02X -> %02X", va, old as c_int, *p as c_int);
    } else if is(cs!("count")) && argc >= 5 {
        let p = harness_sum_va(strtoul(a(1), core::ptr::null_mut(), 16)) as *const u8;
        let stride = strtoul(a(2), core::ptr::null_mut(), 16);
        let n = atoi(a(3));
        let mut used = 0;
        let mask = strtoul(a(4), core::ptr::null_mut(), 16) as u8;
        let mut i = 0;
        while !p.is_null() && i < n {
            if *p.add((i as u32).wrapping_mul(stride) as usize) & mask != 0 {
                used += 1;
            }
            i += 1;
        }
        out!("count %s: %d of %d", a(1), used, n);
    } else if is(cs!("dumpdata")) && argc >= 3 {
        let rows = dumpdata(a(1), a(2));
        out!("dumpdata: %d symbols", rows);
    } else if is(cs!("flag")) && argc >= 2 {
        let cur = gi(G_CUR_LEVEL_INDEX);
        if argc >= 3 {
            harness_set_flag(cur, a(1), (atoi(a(2)) != 0) as c_int);
        }
        out!("flag %s (level %d) = %d", a(1), cur, harness_get_flag(cur, a(1)));
    } else if is(cs!("flagl")) && argc >= 3 {
        let level = atoi(a(1));
        if argc >= 4 {
            harness_set_flag(level, a(2), (atoi(a(3)) != 0) as c_int);
        }
        out!("flag %s (level %d) = %d", a(2), level, harness_get_flag(level, a(2)));
    } else if is(cs!("savenow")) {
        out!("savenow: %s", rq(run_sync(savenow_body, core::ptr::null_mut())));
    } else if is(cs!("call0")) && argc >= 2 {
        CALL_ADDR = strtoul(a(1), core::ptr::null_mut(), 16);
        CALL_COUNT = if argc >= 3 { atoi(a(2)) } else { 1 };
        out!("call0 %06X x%d: %s", CALL_ADDR, CALL_COUNT, rq(run_sync(call0_body, core::ptr::null_mut())));
    } else if is(cs!("calli")) && argc >= 3 {
        CALL_ADDR = strtoul(a(1), core::ptr::null_mut(), 16);
        CALL_ARGS[0] = strtoul(a(2), core::ptr::null_mut(), 0) as usize;
        CALL_ARGS[1] = if argc >= 4 { strtoul(a(3), core::ptr::null_mut(), 0) as usize } else { 0 };
        out!("calli %06X: %s", CALL_ADDR, rq(run_sync(calli_body, core::ptr::null_mut())));
    } else if is(cs!("callt")) && argc >= 3 {
        CALL_ADDR = strtoul(a(1), core::ptr::null_mut(), 16);
        CALL_ARGS[7] = strtoul(a(2), core::ptr::null_mut(), 0) as usize;
        CALL_ARGC = if argc as c_int - 3 > 6 { 6 } else { argc as c_int - 3 };
        for i in 0..CALL_ARGC.max(0) as usize {
            CALL_ARGS[i] = strtoul(a(3 + i), core::ptr::null_mut(), 0) as usize;
        }
        out!("callt %06X: %s", CALL_ADDR, rq(run_sync(callt_body, core::ptr::null_mut())));
    } else if is(cs!("callstr")) && argc >= 3 {
        CALL_ADDR = strtoul(a(1), core::ptr::null_mut(), 16);
        lstrcpyn(CALL_STR.as_mut_ptr() as *mut c_char, a(2), 64);
        tilde_to_space(CALL_STR.as_mut_ptr());
        CALL_ARGS[0] = 0;
        CALL_ARGS[1] = if argc >= 5 { strtol(a(4), core::ptr::null_mut(), 0) as isize as usize } else { 0 };
        if argc >= 4 {
            let s = a(3) as *const u8;
            let mut has_dot = false;
            let mut k = 0;
            while *s.add(k) != 0 {
                if *s.add(k) == b'.' {
                    has_dot = true;
                }
                k += 1;
            }
            if has_dot {
                let f = atof(a(3)) as f32;
                CALL_ARGS[0] = f.to_bits() as usize;
            } else {
                CALL_ARGS[0] = strtol(a(3), core::ptr::null_mut(), 0) as isize as usize;
            }
        }
        out!("callstr %06X %s: %s", CALL_ADDR, CALL_STR.as_ptr(), rq(run_sync(callstr_body, core::ptr::null_mut())));
    } else if is(cs!("navgoto")) && argc >= 2 {
        let nav = harness_navpoint_find(a(1));
        if cur_character().is_null() || nav.is_null() {
            out!("navgoto %s: no character or no such navpoint", a(1));
        } else {
            core::ptr::copy_nonoverlapping(fptr(nav, NAV_POS), TP_POS.as_mut_ptr(), 3);
            TP_LAYER = ri(nav, NAV_LAYER);
            run_sync(teleport_body_c, core::ptr::null_mut());
            out!("navgoto %s: %.2f %.2f %.2f layer %d", a(1), TP_POS[0] as f64, TP_POS[1] as f64, TP_POS[2] as f64,
                 TP_LAYER);
        }
    } else if is(cs!("posgoto")) && argc >= 5 {
        TP_POS[0] = atof(a(1)) as f32;
        TP_POS[1] = atof(a(2)) as f32;
        TP_POS[2] = atof(a(3)) as f32;
        TP_LAYER = atoi(a(4));
        // (the C++ evaluates the arguments before the call: the position is printed as set)
        let (x, y, z, l) = (TP_POS[0] as f64, TP_POS[1] as f64, TP_POS[2] as f64, TP_LAYER);
        let ok = run_sync(teleport_body_c, core::ptr::null_mut());
        out!("posgoto %.2f %.2f %.2f layer %d: %s", x, y, z, l, rq(ok));
    } else if is(cs!("speedkey")) && argc >= 2 {
        harness_agent_speed((atoi(a(1)) != 0) as c_int);
        out!("speedkey %s: ok", a(1));
    } else if is(cs!("configkey")) {
        harness_agent_config();
        out!("configkey: ok");
    } else if is(cs!("modfile")) && argc >= 2 {
        // the mod whose file of this name the game uses (in the log); `modfile reread` first reads the running mods again, as after a Save into one
        join_words(&raw mut MOD_FILE as *mut _, 64, &argv[..argc], 1);
        let ok = run_sync(mod_file_body, core::ptr::null_mut());
        out!("modfile %s: %s", a(1), rq(ok));
    } else if is(cs!("settingspage")) && argc >= 2 {
        // the settings pages (round 19): 1 or a page's name opens them, 0 closes them, old opens the game's own Options screen, fit checks
        // that the texts fit at this game size
        join_words(&raw mut SETTINGS_PAGE as *mut _, 16, &argv[..argc], 1);
        let ok = run_sync(settings_page_body, core::ptr::null_mut());
        out!("settingspage %s: %s", a(1), rq(ok));
    } else if is(cs!("applysetting")) {
        APPLY_ARGS = argv;
        APPLY_ARGC = argc;
        APPLY_TEXT[0] = 0;
        run_sync(apply_setting_body, core::ptr::null_mut());
        out!("applysetting %s: %s", if argc > 1 { a(1) } else { cs!("(none)") }, APPLY_TEXT.as_ptr());
    } else if is(cs!("shop")) && argc >= 2 {
        join_words(SHOP_NAME.as_mut_ptr(), 64, &argv[..argc], 1);
        let ok = run_sync(shop_body, core::ptr::null_mut());
        out!("shop %s: %s", SHOP_NAME.as_ptr(), rq(ok));
    } else if is(cs!("npcgoto")) && argc >= 2 {
        let mut name = [0u8; 64];
        join_words(name.as_mut_ptr(), 64, &argv[..argc], 1);
        let ch = cur_character();
        let npc = harness_find_character(name.as_ptr() as *const c_char);
        if ch.is_null() || npc.is_null() {
            out!("npcgoto %s: no character or no such NPC", name.as_ptr());
        } else {
            let mut pos = [0.0f32; 3];
            core::ptr::copy_nonoverlapping(fptr(npc, CH_POS), pos.as_mut_ptr(), 3);
            out!("npcgoto %s: NPC at %.2f %.2f %.2f", name.as_ptr(), pos[0] as f64, pos[1] as f64, pos[2] as f64);
            TP_POS = pos;
            TP_POS[0] = (w(TP_POS[0]) + 4.0) as f32;
            TP_LAYER = ri(npc, CH_LAYER);
            run_sync(teleport_body_c, core::ptr::null_mut());
        }
    } else if is(cs!("nudge")) && argc >= 3 {
        let ch = cur_character();
        if !ch.is_null() {
            let p = fptr(ch, CH_POS) as *mut f32;
            *p = (w(*p) + w(atof(a(1)) as f32)) as f32;
            *p.add(2) = (w(*p.add(2)) + w(atof(a(2)) as f32)) as f32;
            out!("nudge: %.2f %.2f %.2f", *p as f64, *p.add(1) as f64, *p.add(2) as f64);
        }
    } else if is(cs!("level")) && argc >= 3 {
        lstrcpyn(LEVEL_NAME.as_mut_ptr() as *mut c_char, a(1), 32);
        lstrcpyn(LEVEL_SCRIPT.as_mut_ptr() as *mut c_char, a(2), 32);
        out!("level %s %s: %s", a(1), a(2), rq(run_sync(change_level, core::ptr::null_mut())));
    } else if is(cs!("summon")) && argc >= 2 {
        SUMMON_SPELL = atoi(a(1));
        let fl = ga(G_PLAYER_FREE_LIST);
        if rp(fl, PFL_NEXT) == fl {
            out!("summon %d: refused, no free Player record (5: the party and one summon)", SUMMON_SPELL);
        } else if super::summon_plan::summon_pool_busy(gu(G_GAME_FLAGS), v(K_GF_CUTSCENE) as u32, summon_mempool.offset) {
            out!("summon %d: refused, a cutscene's animations are in the summon memory", SUMMON_SPELL);
        } else {
            out!("summon %d: %s", SUMMON_SPELL, rq(run_sync(summon_body, core::ptr::null_mut())));
        }
    } else if is(cs!("knock")) && argc >= 2 {
        KNOCK_MS = atoi(a(1));
        out!("knock %d: %s", KNOCK_MS, rq(run_sync(knock_body, core::ptr::null_mut())));
    } else if is(cs!("goldpile")) && argc >= 2 {
        GOLD_AMOUNT = atoi(a(1));
        out!("goldpile %d: %s", GOLD_AMOUNT, rq(run_sync(goldpile_body, core::ptr::null_mut())));
    } else if is(cs!("bag")) && argc >= 2 {
        BAG_COUNT = atoi(a(1));
        if argc >= 3 {
            lstrcpyn(BAG_ITEM.as_mut_ptr() as *mut c_char, a(2), 48);
            tilde_to_space(BAG_ITEM.as_mut_ptr());
        }
        out!("bag %d: %s", BAG_COUNT, rq(run_sync(bag_body, core::ptr::null_mut())));
    } else if is(cs!("firewall")) && argc >= 2 {
        FIREWALL_COUNT = atoi(a(1));
        FIREWALL_START = if argc >= 3 { atof(a(2)) as f32 } else { 6.0 };
        FIREWALL_BY_SUMMON = (argc >= 4 && ieq(a(3), cs!("summon"))) as c_int;
        out!("firewall %d: %s", FIREWALL_COUNT, rq(run_sync(firewall_body, core::ptr::null_mut())));
    } else if is(cs!("spellhit")) && argc >= 4 {
        HIT_TARGET = strtoul(a(1), core::ptr::null_mut(), 16) as usize as *mut u8;
        HIT_SPELL = strtol(a(2), core::ptr::null_mut(), 16);
        HIT_POWER = atof(a(3)) as f32;
        out!("spellhit: %s", rq(run_sync(spellhit_body, core::ptr::null_mut())));
    } else if (is(cs!("npckill")) && argc >= 2) || (is(cs!("npchp")) && argc >= 3) {
        let r = calloc(1, core::mem::size_of::<NpcRequest>()) as *mut NpcRequest;
        let kill = is(cs!("npckill"));
        (*r).frac = if kill { -1.0 } else { atof(a(1)) as f32 };
        join_words((*r).name.as_mut_ptr(), 64, &argv[..argc], if kill { 1 } else { 2 });
        // (the C++ formats after the call: the name is read before the game thread frees the block? No: after.
        // The request is freed by the body; keep a copy of the name for the line, as the C++'s line reads r->name
        // after run_sync returns, which on the game thread is after the free.)
        let mut name = [0u8; 64];
        name.copy_from_slice(&(*r).name);
        let ok = run_sync(npc_body, r as *mut c_void);
        out!("%s %s: %s", c, name.as_ptr(), rq(ok));
    } else if is(cs!("exitto")) && argc >= 3 {
        lstrcpyn(LEVEL_NAME.as_mut_ptr() as *mut c_char, a(1), 32);
        lstrcpyn(LEVEL_SCRIPT.as_mut_ptr() as *mut c_char, a(2), 32);
        EXIT_ENTRY = if argc > 3 { atoi(a(3)) } else { 1 };
        out!("exitto %s %s %d: %s", a(1), a(2), EXIT_ENTRY, rq(run_sync(exitto_body, core::ptr::null_mut())));
    } else if (is(cs!("join")) || is(cs!("xpto"))) && argc >= 3 {
        lstrcpyn(JOIN_NAME.as_mut_ptr() as *mut c_char, a(1), 32);
        JOIN_LEVEL = atoi(a(2));
        JOIN_XP_ONLY = is(cs!("xpto"));
        out!("%s %s %d: %s", c, JOIN_NAME.as_ptr(), JOIN_LEVEL, rq(run_sync(join_body, core::ptr::null_mut())));
    } else if is(cs!("dlg")) {
        dlg(if argc > 1 { atoi(a(1)) } else { 8 });
    } else if is(cs!("items")) {
        items(if argc > 1 { atof(a(1)) as f32 } else { 15.0 });
    } else if is(cs!("party")) {
        let mut n = 0;
        let (mut o, s) = living_first();
        let cur = cur_character();
        while !o.is_null() && o != s && n < 16 {
            if ri(o, CH_TYPE) == 7 {
                n += 1;
                let p = fptr(o, CH_POS);
                out!("party %s%s pos %.2f %.2f %.2f layer %d hp %.0f flags %x", if o == cur { cs!("*") } else { cs!("") },
                     rs(o, CH_NAME), *p as f64, *p.add(1) as f64, *p.add(2) as f64, ri(o, CH_LAYER),
                     rf(o, CH_HP) as f64, ru(o, CH_FLAGS));
            }
            o = rp(o, CH_LIVE_NEXT);
        }
        if n == 0 {
            out!("party: none");
        }
    } else if is(cs!("doors")) {
        DOORS_RADIUS = if argc >= 2 { atof(a(1)) as f32 } else { 60.0 };
        if !run_sync(doors_body, core::ptr::null_mut()) {
            out!("doors: no window");
        }
    } else if is(cs!("dooropen")) && argc >= 3 {
        DOOR_INDEX = atoi(a(1));
        DOOR_OPEN_WANT = (atoi(a(2)) != 0) as c_int;
        if !run_sync(dooropen_body, core::ptr::null_mut()) {
            out!("dooropen: no window");
        }
    } else if is(cs!("talkto")) && argc >= 2 {
        talkto(a(1));
    } else if is(cs!("open")) && argc >= 2 {
        OPEN_TARGET = strtoul(a(1), core::ptr::null_mut(), 16) as usize as *mut u8;
        out!("open %s: %s", a(1), rq(run_sync(open_body, core::ptr::null_mut())));
    } else if is(cs!("npcdead")) && argc >= 2 {
        let mut name = [0u8; 64];
        join_words(name.as_mut_ptr(), 64, &argv[..argc], 1);
        let np = name.as_ptr() as *const c_char;
        out!("npcdead %s: script object %d, dead %d", np, harness_script_object_find(np), (harness_npc_is_dead(np) != 0) as c_int);
    } else if is(cs!("identify")) && argc >= 2 {
        let mut name = [0u8; 96];
        join_words(name.as_mut_ptr(), 96, &argv[..argc], 1);
        tilde_to_space(name.as_mut_ptr());
        let np = name.as_ptr() as *const c_char;
        let t = harness_item_type_find(np);
        if t < 0 {
            out!("identify %s: no such item type", np);
        } else {
            let it = elem(ga(G_ITEM_TYPES), S_ITEM_TYPE, t as usize);
            let before = ru(it, IT_FLAGS);
            store(at(it, IT_FLAGS), IT_FLAGS, (before & !1u32) as i64);
            out!("identify %s: type %d, flags %X -> %X", np, t, before, ru(it, IT_FLAGS));
        }
    } else if is(cs!("useitem")) && argc >= 2 {
        join_words(USE_NAME.as_mut_ptr(), 96, &argv[..argc], 1);
        let ok = run_sync(useitem_body, core::ptr::null_mut());
        out!("useitem %s: %s", USE_NAME.as_ptr(), rq(ok));
    } else if is(cs!("battle")) {
        let mut line = [0u8; 256];
        join_words(line.as_mut_ptr(), 256, &argv[..argc], 1);
        if !run_sync(battle_body, line.as_mut_ptr() as *mut c_void) {
            out!("battle: no window");
        }
    } else if is(cs!("editor")) {
        let mut line = [0u8; 1024];
        join_words(line.as_mut_ptr(), 1024, &argv[..argc], 1);
        if !run_sync(editor_body, line.as_mut_ptr() as *mut c_void) {
            out!("editor: no window");
        }
    } else if is(cs!("skirmish")) {
        let mut line = [0u8; 256];
        join_words(line.as_mut_ptr(), 256, &argv[..argc], 1);
        if !run_sync(skirmish_body, line.as_mut_ptr() as *mut c_void) {
            out!("skirmish: no window");
        }
    } else if is(cs!("saveedit")) {
        let mut line = [0u8; 256];
        join_words(line.as_mut_ptr(), 256, &argv[..argc], 1);
        if !run_sync(saveedit_body, line.as_mut_ptr() as *mut c_void) {
            out!("saveedit: no window");
        }
    } else if is(cs!("book")) {
        let mut line = [0u8; 256];
        join_words(line.as_mut_ptr(), 256, &argv[..argc], 1);
        if !run_sync(book_body, line.as_mut_ptr() as *mut c_void) {
            out!("book: no window");
        }
    } else if is(cs!("quit")) {
        super::trace::flush();
        harness_set_state(3);
        out!("quit: requested");
    } else {
        out!("unknown command: %s", c);
    }
}
/// battle ...: battle.rs (round 19). Its lines go into agent\battle.txt too (from the first command of a run on): one answer holds 16 KB
/// at most, which a long battle's lists fill.
unsafe extern "C" fn battle_body(line: *mut c_void) {
    static mut STARTED: bool = false;
    let line = core::ffi::CStr::from_ptr(line as *const c_char).to_string_lossy();
    let mut path = [0u8; MAX_PATH];
    path_of(&mut path, cs!("battle.txt"));
    let f = fopen(path.as_ptr() as *const c_char, if STARTED { cs!("a") } else { cs!("w") });
    STARTED = true;
    let frame = gi(G_EXP_FRAME);
    super::battle::run(&line, &mut |text| {
        let text = alloc::format!("{text}\0");
        out!("%s", text.as_ptr());
        if !f.is_null() {
            let text = alloc::format!("{frame} {}\n\0", &text[..text.len() - 1]);
            fputs(text.as_ptr() as *const c_char, f);
        }
    });
    if !f.is_null() {
        fclose(f);
    }
}
/// editor ...: the script editor's undo (editor.rs, round 20).
unsafe extern "C" fn editor_body(line: *mut c_void) {
    let line = core::ffi::CStr::from_ptr(line as *const c_char).to_string_lossy();
    super::editor::run(&line, &mut |text| {
        let text = alloc::format!("{text}\0");
        out!("%s", text.as_ptr());
    });
}
/// skirmish ...: the battle mode's commands (crate::skirmish, round 19).
unsafe extern "C" fn skirmish_body(line: *mut c_void) {
    let line = core::ffi::CStr::from_ptr(line as *const c_char).to_string_lossy();
    crate::skirmish::command(&line, &mut |text| {
        let text = alloc::format!("{text}\0");
        out!("%s", text.as_ptr());
    });
}
/// saveedit rows|fit: the save editor's screen (crate::save_screen, round 20).
unsafe extern "C" fn saveedit_body(line: *mut c_void) {
    let line = core::ffi::CStr::from_ptr(line as *const c_char).to_string_lossy();
    crate::save_screen::screen::command(&line, &mut |text| {
        let text = alloc::format!("{text}\0");
        out!("%s", text.as_ptr());
    });
}
/// book [list|blind|tables]: what the encyclopedia holds (crate::encyclopedia::record, round 23).
unsafe extern "C" fn book_body(line: *mut c_void) {
    let line = core::ffi::CStr::from_ptr(line as *const c_char).to_string_lossy();
    crate::encyclopedia::record::command(&line, &mut |text| {
        let text = alloc::format!("{text}\0");
        out!("%s", text.as_ptr());
    }, &mut |list| {
        let mut path = [0u8; MAX_PATH];
        path_of(&mut path, cs!("book.txt"));
        let f = fopen(path.as_ptr() as *const c_char, cs!("wb"));
        if !f.is_null() {
            fwrite(list.as_ptr() as *const c_void, 1, list.len(), f);
            fclose(f);
        }
    });
}
unsafe extern "C" fn teleport_body_c(a: *mut c_void) {
    teleport_body(a)
}

unsafe fn dlg(want: c_int) {
    let tb = ga(G_DLG_TEXT_BOX);
    let tp = ga(G_DLG_TOPIC_BOX);
    let cv = ga(G_CONVERSATION_ACTIVE);
    let nm = rs(cv, CV_NAME);
    out!("dlg: mode %d, state %d, speaker %s", gi(G_DIALOGUE_MODE), ri(cv, CV_STATE), if nm.is_null() { cs!("-") } else { nm });
    let count = ri(tb, DB_COUNT);
    let first = ri(tb, DB_FIRST);
    let mut i = if count > want { count - want } else { 0 };
    while i < count {
        let ln = elem(at(tb, DB_LINE), S_DLG_LINE, ((first + i) % 64) as usize);
        let text = rs(ln, DL_TEXT);
        if !text.is_null() {
            out!("  line %d: %.300s", ri(ln, DL_KIND), text);
        }
        i += 1;
    }
    let (x, y, tc) = (ri(tp, DT_X), ri(tp, DT_Y), ri(tp, DT_COUNT));
    out!("  box %d %d (more / end here in text mode), %d topics", x, y, tc);
    let mut i = 0;
    while i < tc && i < 64 {
        let e = elem(at(tp, DT_ENTRY), S_DLG_TOPIC_ENTRY, i as usize);
        let topic = rp(e, DTE_TOPIC);
        let text = if topic.is_null() { core::ptr::null() } else { rs(topic, TOPIC_TEXT) };
        out!("  topic %d at %d %d: %.200s", i, x + 20, y + ri(e, DTE_TOP) + ri(tp, DT_SCROLL) + ri(e, DTE_HEIGHT) / 2,
             if text.is_null() { cs!("-") } else { text });
        i += 1;
    }
}

unsafe fn items(r: f32) {
    let me = cur_character();
    let mut shown = 0;
    let (mut o, s) = obj_first();
    while !me.is_null() && !o.is_null() && o != s && shown < 40 {
        let ty = ri(o, OB_TYPE);
        if ty != 3 && ty != 11 {
            o = rp(o, OB_NEXT);
            continue;
        }
        let op = fptr(o, OB_POS);
        let mp = fptr(me, CH_POS);
        let dx = (w(*op) - w(*mp)) as f32;
        let dy = (w(*op.add(1)) - w(*mp.add(1))) as f32;
        let dz = (w(*op.add(2)) - w(*mp.add(2))) as f32;
        let dd = sqrtf((w(dx) * w(dx) + w(dy) * w(dy) + w(dz) * w(dz)) as f32);
        if dd > r {
            o = rp(o, OB_NEXT);
            continue;
        }
        let mut names = [0u8; 400];
        let mut len: isize = 0;
        let n = if ty == 3 { 1 } else { ri(o, CT_NUM_ITEMS) };
        let mut i = 0;
        while i < n && (i as i64) < v(K_MAX_CONTAINER_ITEMS) {
            let it = if ty == 3 { o } else { *(at(o, CT_ITEMS) as *const *mut u8).add(i as usize) };
            let item = if it.is_null() { core::ptr::null_mut() } else { rp(it, IO_ITEM) };
            let ity = if item.is_null() { core::ptr::null_mut() } else { rp(item, II_TYPE) };
            let nm = if ity.is_null() { core::ptr::null() } else { rs(ity, IT_NAME) };
            len += snprintf_ms!(names.as_mut_ptr().offset(len) as *mut c_char, (400 - len - 1) as usize,
                                  cs!("%s%s x%d"), if i != 0 { cs!(", ") } else { cs!("") },
                                  if nm.is_null() { cs!("?") } else { nm }, if it.is_null() { 0 } else { ri(it, IO_COUNT) })
                as isize;
            if len >= 400 - 40 {
                break;
            }
            i += 1;
        }
        out!("items: %s %p at %.1f (flags %X): %s", if ty == 3 { cs!("item") } else { cs!("container") }, o, dd as f64,
             ru(o, OB_OBJ_FLAGS), names.as_ptr());
        shown += 1;
        o = rp(o, OB_NEXT);
    }
    if shown == 0 {
        out!("items: none within %.1f", r as f64);
    }
}

unsafe fn talkto(arg: *const c_char) {
    let mut want = [0u8; 64];
    lstrcpyn(want.as_mut_ptr() as *mut c_char, arg, 64);
    tilde_to_space(want.as_mut_ptr());
    let wp = want.as_ptr() as *const c_char;
    let wl = strlen(wp);
    let me = cur_character();
    let mut best: *mut u8 = core::ptr::null_mut();
    let mut bestd = 1e30f32;
    let mut skipped = 0;
    let mask = (v(K_CF_SUMMONLIKE) | v(K_CF_HIDDEN) | v(K_CF_DEAD)) as u32;
    let (mut o, s) = living_first();
    while !me.is_null() && !o.is_null() && o != s {
        if _strnicmp(rs(o, CH_NAME), wp, wl) != 0 {
            o = rp(o, CH_LIVE_NEXT);
            continue;
        }
        if ru(o, CH_FLAGS) & mask != 0 {
            skipped += 1;
            o = rp(o, CH_LIVE_NEXT);
            continue;
        }
        let op = fptr(o, CH_POS);
        let mp = fptr(me, CH_POS);
        let dx = (w(*op) - w(*mp)) as f32;
        let dz = (w(*op.add(2)) - w(*mp.add(2))) as f32;
        let q = w(dx) * w(dx) + w(dz) * w(dz);
        if q < w(bestd) {
            bestd = q as f32;
            best = o;
        }
        o = rp(o, CH_LIVE_NEXT);
    }
    if best.is_null() {
        out!("talkto %s: no such character (%d hidden or disabled skipped)", wp, skipped);
    } else {
        TALK_TARGET = best;
        let ok = run_sync(talkto_body, core::ptr::null_mut());
        out!("talkto %s: %s at %.1f, %s", wp, rs(best, CH_NAME), sqrtf(bestd) as f64, rq(ok));
    }
}

/// dumpdata OUT TABLE: the records (Sum.exe address, size, bytes) of every data symbol of an address table.
unsafe fn dumpdata(outp: *const c_char, table: *const c_char) -> c_int {
    let f = CreateFileA(table, GENERIC_READ, 1, core::ptr::null_mut(), OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL,
                        core::ptr::null_mut());
    let o = fopen(outp, cs!("wb"));
    let mut rows = 0;
    if f != INVALID_HANDLE_VALUE && !o.is_null() {
        let mut buf = [0u8; 4096];
        let mut sc = Scanner { f, buf: &mut buf, len: 0, pos: 0, eof: false };
        loop {
            let (Some(orig), Some(size), Some(_va)) = (sc.hex(), sc.hex(), sc.hex()) else { break };
            let (orig, size) = (orig as u32, size as u32);
            if orig < 0x57db40 || size == 0 || size > 0x10000 {
                continue;
            }
            let src = harness_sum_va(orig);
            if src.is_null() {
                continue;
            }
            fwrite(&orig as *const u32 as *const c_void, 4, 1, o);
            fwrite(&size as *const u32 as *const c_void, 4, 1, o);
            fwrite(src, size as usize, 1, o);
            rows += 1;
        }
    }
    if f != INVALID_HANDLE_VALUE {
        CloseHandle(f);
    }
    if !o.is_null() {
        fclose(o);
    }
    rows
}
/// fscanf's "%x" on a file: white space, an optional sign, an optional 0x, hex digits.
struct Scanner<'a> {
    f: Handle,
    buf: &'a mut [u8; 4096],
    len: usize,
    pos: usize,
    eof: bool,
}
impl Scanner<'_> {
    unsafe fn peek(&mut self) -> Option<u8> {
        if self.pos >= self.len {
            if self.eof {
                return None;
            }
            let mut n = 0u32;
            if ReadFile(self.f, self.buf.as_mut_ptr() as *mut c_void, 4096, &mut n, core::ptr::null_mut()) == 0 || n == 0 {
                self.eof = true;
                return None;
            }
            self.len = n as usize;
            self.pos = 0;
        }
        Some(self.buf[self.pos])
    }
    unsafe fn hex(&mut self) -> Option<u64> {
        while let Some(c) = self.peek() {
            if c == b' ' || c == b'\t' || c == b'\r' || c == b'\n' || c == 0x0b || c == 0x0c {
                self.pos += 1;
            } else {
                break;
            }
        }
        let mut neg = false;
        if let Some(c) = self.peek() {
            if c == b'-' || c == b'+' {
                neg = c == b'-';
                self.pos += 1;
            }
        }
        let mut v: u64 = 0;
        let mut digits = 0;
        if self.peek() == Some(b'0') {
            self.pos += 1;
            digits = 1;
            if let Some(b'x' | b'X') = self.peek() {
                self.pos += 1;
                digits = 0;
            }
        }
        while let Some(c) = self.peek() {
            let d = match c {
                b'0'..=b'9' => c - b'0',
                b'a'..=b'f' => c - b'a' + 10,
                b'A'..=b'F' => c - b'A' + 10,
                _ => break,
            };
            v = v.wrapping_mul(16).wrapping_add(d as u64);
            digits += 1;
            self.pos += 1;
        }
        if digits == 0 {
            return None;
        }
        Some(if neg { v.wrapping_neg() } else { v })
    }
}

unsafe fn write_result() {
    let mut tmp = [0u8; MAX_PATH];
    let mut dst = [0u8; MAX_PATH];
    path_of(&mut tmp, cs!("result.tmp"));
    path_of(&mut dst, cs!("result.txt"));
    let f = CreateFileA(tmp.as_ptr() as *const c_char, GENERIC_WRITE, 0, core::ptr::null_mut(), CREATE_ALWAYS,
                        FILE_ATTRIBUTE_NORMAL, core::ptr::null_mut());
    if f == INVALID_HANDLE_VALUE {
        return;
    }
    let mut wr = 0u32;
    WriteFile(f, OUT.as_ptr() as *const c_void, OUT_LEN as u32, &mut wr, core::ptr::null_mut());
    CloseHandle(f);
    MoveFileExA(tmp.as_ptr() as *const c_char, dst.as_ptr() as *const c_char, MOVEFILE_REPLACE_EXISTING);
}

// ---- frame mode ----
const FRAME_SIZE: usize = 65536;
pub struct Lines {
    pub b: [u8; FRAME_SIZE],
    pub len: usize,
}
static mut FRAME: Lines = Lines { b: [0; FRAME_SIZE], len: 0 };
static mut FRAME_PC: usize = 0;
static mut FRAME_WAIT: c_int = -1;
static FRAME_READY: AtomicI32 = AtomicI32::new(0);
static FRAME_DONE: AtomicI32 = AtomicI32::new(0);

/// frame_emit: one line, `_vsnprintf` into the room left (minus 2), then '\n'.
macro_rules! emit {
    ($l:expr, $fmt:literal $(, $a:expr)* $(,)?) => {{
        let l: &mut Lines = $l;
        let room = FRAME_SIZE - l.len - 2;
        let n = snprintf_ms!(l.b.as_mut_ptr().add(l.len) as *mut c_char, room, cs!($fmt) $(, $a)*);
        if n > 0 {
            l.len += n as usize;
        }
        l.b[l.len] = b'\n';
        l.len += 1;
        l.b[l.len] = 0;
    }};
}

unsafe fn frame_read_only(c: *const c_char) -> bool {
    for s in [cs!("info"), cs!("frame"), cs!("peek"), cs!("party"), cs!("count"), cs!("dlg"), cs!("items"),
              cs!("npcdead"), cs!("quit")] {
        if ieq(c, s) {
            return true;
        }
    }
    false
}
unsafe fn is_number(s: *const c_char) -> bool {
    !s.is_null() && *s >= b'0' as c_char && *s <= b'9' as c_char
}

/// One script line into frame steps; false for a read-only command.
pub unsafe fn frame_expand(l: &mut Lines, src: *const c_char) -> bool {
    let mut line = [0u8; 512];
    let mut argv: [*mut c_char; 12] = [core::ptr::null_mut(); 12];
    lstrcpyn(line.as_mut_ptr() as *mut c_char, src, 512);
    let argc = tokenize(line.as_mut_ptr(), &mut argv);
    if argc == 0 || *argv[0] == b'#' as c_char {
        return false;
    }
    let a = |i: usize| argv[i] as *const c_char;
    let c = a(0);
    if ieq(c, cs!("click")) {
        let mut b = cs!("left");
        let mut ai = 1;
        if argc > 1 && !is_number(a(1)) {
            b = a(1);
            ai = 2;
        }
        if argc >= ai + 2 {
            emit!(l, "move %s %s", a(ai), a(ai + 1));
            emit!(l, "waitframes 4");
            ai += 2;
        }
        emit!(l, "down %s", b);
        emit!(l, "waitframes %d", if argc > ai { atoi(a(ai)) } else { 5 });
        emit!(l, "up %s", b);
    } else if (ieq(c, cs!("key")) || ieq(c, cs!("postkey"))) && argc >= 2 {
        let post = ieq(c, cs!("postkey"));
        emit!(l, "%s %s", if post { cs!("postkeydown") } else { cs!("keydown") }, a(1));
        emit!(l, "waitframes %d", if argc > 2 { atoi(a(2)) } else { 5 });
        emit!(l, "%s %s", if post { cs!("postkeyup") } else { cs!("keyup") }, a(1));
    } else if ieq(c, cs!("drag")) && argc >= 5 {
        let (x0, y0, x1, y1) = (atoi(a(1)), atoi(a(2)), atoi(a(3)), atoi(a(4)));
        emit!(l, "move %d %d", x0, y0);
        emit!(l, "waitframes 4");
        emit!(l, "down left");
        emit!(l, "waitframes 5");
        for i in 1..=10 {
            emit!(l, "move %d %d", x0 + (x1 - x0) * i / 10, y0 + (y1 - y0) * i / 10);
            emit!(l, "waitframes 2");
        }
        emit!(l, "waitframes 4");
        emit!(l, "up left");
    } else if ieq(c, cs!("wait")) && argc >= 2 {
        let ms = atof(a(1));
        let dt_ms = gf(G_EXP_DT) as f64 * 1000.0;
        emit!(l, "waitframes %d", if dt_ms > 0.0 { crate::glue::cvtt((ms + dt_ms - 0.001) / dt_ms) } else { 0 });
    } else {
        emit!(l, "%s", src);
        return !frame_read_only(c);
    }
    true
}

/// sscanf(line, "%31s %d", word, &value).
unsafe fn scan_word_int(line: *const u8, word: &mut [u8; 32], value: &mut c_int) {
    let sp = |c: u8| c == b' ' || c == b'\t' || c == b'\r' || c == b'\n' || c == 0x0b || c == 0x0c;
    let mut p = line;
    while *p != 0 && sp(*p) {
        p = p.add(1);
    }
    let mut k = 0;
    while *p != 0 && !sp(*p) && k < 31 {
        word[k] = *p;
        k += 1;
        p = p.add(1);
    }
    word[k] = 0;
    if k == 0 {
        return;
    }
    if *p != 0 && !sp(*p) {
        return; // the word was longer than 31: %d meets its rest and fails
    }
    while *p != 0 && sp(*p) {
        p = p.add(1);
    }
    let mut neg = false;
    if *p == b'-' || *p == b'+' {
        neg = *p == b'-';
        p = p.add(1);
    }
    if !(*p).is_ascii_digit() {
        return;
    }
    let mut v: i64 = 0;
    while (*p).is_ascii_digit() {
        v = v.wrapping_mul(10).wrapping_add((*p - b'0') as i64);
        p = p.add(1);
    }
    *value = if neg { v.wrapping_neg() as c_int } else { v as c_int };
}

/// The game thread, at every frame boundary.
pub unsafe fn frame(_frame: c_int) {
    GAME_TID.store(GetCurrentThreadId(), Ordering::SeqCst);
    super::battle::frame();
    steps();
}

/// While the photo mode is on (photo.rs) the frame counter stands still, and a wait counts the mode's own pictures: this many are left, or -1.
static mut PHOTO_WAIT: c_int = -1;

/// The script's lines up to the next wait.
pub unsafe fn steps() {
    if FRAME_READY.load(Ordering::SeqCst) == 0 {
        return;
    }
    while FRAME_PC < FRAME.len {
        let p = FRAME.b.as_ptr().add(FRAME_PC);
        let rest = FRAME.len - FRAME_PC;
        let mut n = 0;
        while n < rest && *p.add(n) != b'\n' && *p.add(n) != 0 {
            n += 1;
        }
        let has_end = n < rest && *p.add(n) == b'\n';
        let mut line = [0u8; 512];
        let cap = if n + 1 < 512 { n + 1 } else { 512 };
        lstrcpyn(line.as_mut_ptr() as *mut c_char, p as *const c_char, cap);
        let mut word = [0u8; 32];
        let mut value = 0;
        scan_word_int(line.as_ptr(), &mut word, &mut value);
        let fr = gi(G_EXP_FRAME);
        let wp = word.as_ptr() as *const c_char;
        if ieq(wp, cs!("atframe")) {
            if fr < value {
                return;
            }
            if fr > value {
                out!("atframe %d: LATE, already at frame %d", value, fr);
            }
        } else if ieq(wp, cs!("waitframes")) {
            if crate::photo::is_on() {
                if FRAME_WAIT >= 0 {
                    PHOTO_WAIT = FRAME_WAIT.wrapping_sub(fr); // it began before the mode
                    FRAME_WAIT = -1;
                } else if PHOTO_WAIT < 0 {
                    PHOTO_WAIT = value;
                }
                if PHOTO_WAIT > 0 {
                    PHOTO_WAIT -= 1;
                    return;
                }
                PHOTO_WAIT = -1;
                FRAME_PC += n + has_end as usize;
                continue;
            }
            if PHOTO_WAIT >= 0 {
                FRAME_WAIT = fr.wrapping_add(PHOTO_WAIT);
                PHOTO_WAIT = -1;
            }
            if FRAME_WAIT < 0 {
                FRAME_WAIT = fr.wrapping_add(value);
            }
            if fr < FRAME_WAIT {
                return;
            }
            FRAME_WAIT = -1;
        } else {
            super::count(super::C_FRAME_LINES);
            run_line(line.as_mut_ptr());
        }
        FRAME_PC += n + has_end as usize;
    }
    FRAME_READY.store(0, Ordering::SeqCst);
    FRAME_DONE.store(1, Ordering::SeqCst);
}

static mut TEXT: [u8; 16384] = [0; 16384];

/// The part of the text up to the next ';' or '\n' (strcspn).
unsafe fn seg_end(p: *mut u8) -> *mut u8 {
    let mut e = p;
    while *e != 0 && *e != b';' && *e != b'\n' {
        e = e.add(1);
    }
    e
}

unsafe extern "system" fn agent_thread(_: *mut c_void) -> u32 {
    let (mut cmd, mut run, mut ready) = ([0u8; MAX_PATH], [0u8; MAX_PATH], [0u8; MAX_PATH]);
    path_of(&mut cmd, cs!("cmd.txt"));
    path_of(&mut run, cs!("cmd.run"));
    path_of(&mut ready, cs!("ready.txt"));
    let r = CreateFileA(ready.as_ptr() as *const c_char, GENERIC_WRITE, 0, core::ptr::null_mut(), CREATE_ALWAYS,
                        FILE_ATTRIBUTE_NORMAL, core::ptr::null_mut());
    if r != INVALID_HANDLE_VALUE {
        CloseHandle(r);
    }
    loop {
        Sleep(20);
        store(ga(G_MAIN_WND_ACTIVE), G_MAIN_WND_ACTIVE, 1); // never pause for a lost focus
        if MoveFileExA(cmd.as_ptr() as *const c_char, run.as_ptr() as *const c_char, MOVEFILE_REPLACE_EXISTING) == 0 {
            continue;
        }
        let f = CreateFileA(run.as_ptr() as *const c_char, GENERIC_READ, 0, core::ptr::null_mut(), OPEN_EXISTING,
                            FILE_ATTRIBUTE_NORMAL, core::ptr::null_mut());
        let mut n = 0u32;
        if f != INVALID_HANDLE_VALUE {
            ReadFile(f, TEXT.as_mut_ptr() as *mut c_void, (TEXT.len() - 1) as u32, &mut n, core::ptr::null_mut());
            CloseHandle(f);
        }
        TEXT[n as usize] = 0;
        DeleteFileA(run.as_ptr() as *const c_char);
        super::count(super::C_SCRIPTS);
        OUT_LEN = 0;
        OUT[0] = 0;
        if gi(G_EXP_VIRTUAL) != 0 && GAME_TID.load(Ordering::SeqCst) != 0 {
            // frame mode: expand, and hand the script to the game thread unless it only reads
            FRAME.len = 0;
            FRAME.b[0] = 0;
            let mut needs_frames = false;
            let mut p = TEXT.as_mut_ptr();
            while *p != 0 {
                let end = seg_end(p);
                let save = *end;
                *end = 0;
                if frame_expand(&mut FRAME, p as *const c_char) {
                    needs_frames = true;
                }
                *end = save;
                if save == 0 {
                    break;
                }
                p = end.add(1);
            }
            if needs_frames {
                FRAME_PC = 0;
                FRAME_WAIT = -1;
                FRAME_DONE.store(0, Ordering::SeqCst);
                FRAME_READY.store(1, Ordering::SeqCst);
                while FRAME_DONE.load(Ordering::SeqCst) == 0 {
                    Sleep(2);
                }
                out!("done");
                write_result();
                continue;
            }
        }
        let mut p = TEXT.as_mut_ptr();
        while *p != 0 {
            let end = seg_end(p);
            let save = *end;
            *end = 0;
            let mut line = [0u8; 512];
            lstrcpyn(line.as_mut_ptr() as *mut c_char, p as *const c_char, 512);
            run_line(line.as_mut_ptr());
            if save == 0 {
                break;
            }
            p = end.add(1);
        }
        out!("done");
        write_result();
    }
}

/// modern_agent_init: [Debug] Agent=1.
pub unsafe fn init() {
    if harness_host() == 0 || harness_ini_int(cs!("Debug"), cs!("Agent"), 0) == 0 {
        return;
    }
    snprintf_ms!(AGENT_DIR.as_mut_ptr() as *mut c_char, MAX_PATH, cs!("%s\\agent"), harness_dir());
    CreateDirectoryA(AGENT_DIR.as_ptr() as *const c_char, core::ptr::null_mut());
    let mut ready = [0u8; MAX_PATH];
    path_of(&mut ready, cs!("ready.txt"));
    DeleteFileA(ready.as_ptr() as *const c_char);
    harness_add_msg_handler(msg_handler);
    let h = CreateThread(core::ptr::null_mut(), 0, agent_thread, core::ptr::null_mut(), 0, core::ptr::null_mut());
    CloseHandle(h);
    hlog!("modern agent: commands from %s\\cmd.txt", AGENT_DIR.as_ptr());
}

/// RustHarness=2: one script line's expansion compared with the C++'s (agent.cpp calls this after its own).
pub unsafe fn expand_compare(line: *const c_char, cpp_text: *const c_char, cpp_result: c_int) {
    static mut L: Lines = Lines { b: [0; FRAME_SIZE], len: 0 };
    super::count(super::C_EXPAND_CHECKS);
    L.len = 0;
    L.b[0] = 0;
    let r = frame_expand(&mut L, line);
    if (r as c_int) != (cpp_result != 0) as c_int || strcmp(L.b.as_ptr() as *const c_char, cpp_text) != 0 {
        super::count(super::C_EXPAND_DIFFS);
        hlog!("rust harness: frame expansion differs for \"%.200s\": Rust %d \"%.300s\", C++ %d \"%.300s\"", line,
              r as c_int, L.b.as_ptr(), cpp_result, cpp_text);
    }
}
