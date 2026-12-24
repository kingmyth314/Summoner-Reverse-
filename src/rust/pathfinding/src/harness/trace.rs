//! The state trace of repeatable runs (modern/repro.cpp's [Debug] StateTrace, StateTraceScripts, StateTraceRand; the
//! format is described there and in docs/future/repeatable-runs.md). The same lines, byte for byte, from the same
//! fields: the F line's hashes, the D dumps, the T / N script lines, the R rand lines, the E epoch lines and the
//! "# cost" comments. rand / srand and the rand log stay in repro.cpp; this side reads them.
//!
//! Two uses (modern/rust_harness.cpp, [Debug] RustHarness): 1, the trace of the run (the C++ harness off); 2, a second
//! trace beside the C++ one (`<trace>.rs`), written in the same frame from the same state, the trace check. In 2 the
//! rand log and the script call log are the C++ side's, which this side only reads, and the level hooks are wrapped
//! by the C++ side only.
#![allow(static_mut_refs)]
#![allow(clippy::missing_safety_doc)]

use super::fields::*;
use super::sys::*;
use core::ffi::{c_char, c_int, c_void};

// ---- FNV-1a, 64 bits (repro.cpp's fnv) ----
pub struct Fnv {
    pub h: u64,
}
const FNV_PRIME: u64 = 1099511628211;
impl Fnv {
    pub const fn new() -> Fnv {
        Fnv { h: 1469598103934665603 }
    }
    pub unsafe fn bytes(&mut self, p: *const u8, n: usize) {
        for k in 0..n {
            self.h ^= *p.add(k) as u64;
            self.h = self.h.wrapping_mul(FNV_PRIME);
        }
    }
    pub fn b4(&mut self, b: [u8; 4]) {
        for x in b {
            self.h ^= x as u64;
            self.h = self.h.wrapping_mul(FNV_PRIME);
        }
    }
    pub fn i(&mut self, v: i32) {
        self.b4(v.to_le_bytes());
    }
    pub fn u(&mut self, v: u32) {
        self.b4(v.to_le_bytes());
    }
    pub fn f(&mut self, v: f32) {
        self.b4(v.to_bits().to_le_bytes());
    }
    pub unsafe fn fs(&mut self, p: *const f32, n: usize) {
        self.bytes(p as *const u8, n * 4);
    }
    /// At most 64 bytes of a string (repro.cpp's strnlen by hand).
    pub unsafe fn s(&mut self, t: *const c_char) {
        let mut n = 0;
        while n < 64 && *t.add(n) != 0 {
            n += 1;
        }
        self.bytes(t as *const u8, n);
    }
    /// A block, a 64-bit word at a time, the tail bytewise.
    pub unsafe fn blob(&mut self, p: *const u8, n: usize) {
        let mut k = 0;
        while k + 8 <= n {
            let w = (p.add(k) as *const u64).read_unaligned();
            self.h ^= w;
            self.h = self.h.wrapping_mul(FNV_PRIME);
            self.h ^= self.h >> 29;
            k += 8;
        }
        self.bytes(p.add(k), n - k);
    }
}

/// dline::put: `_vsnprintf` into the room, nothing once full.
macro_rules! dput {
    ($d:expr, $fmt:literal $(, $a:expr)* $(,)?) => {{
        let d: &mut $crate::harness::trace::DLine = $d;
        if !d.full() {
            let room = d.room();
            let k = $crate::harness::sys::harness_fmt_ms(d.ptr(), room, $crate::harness::sys::cs!($fmt) $(, $a)*);
            d.after(k);
        }
    }};
}
#[allow(unused_imports)]
pub(crate) use dput;

// ---- dline: the dump line builder (8192 bytes, _vsnprintf, clamped) ----
pub struct DLine {
    pub b: [u8; 8192],
    pub n: usize,
}
impl DLine {
    pub const fn new() -> DLine {
        DLine { b: [0; 8192], n: 0 }
    }
    #[inline(always)]
    pub fn room(&self) -> usize {
        8192 - self.n
    }
    #[inline(always)]
    pub fn ptr(&mut self) -> *mut c_char {
        unsafe { self.b.as_mut_ptr().add(self.n) as *mut c_char }
    }
    /// After one `_vsnprintf` of `k` into the room (dline::put's clamp).
    #[inline(always)]
    pub fn after(&mut self, k: c_int) {
        let room = 8192 - self.n;
        self.n = if k < 0 || k as usize >= room { 8191 } else { self.n + k as usize };
        self.b[self.n] = 0;
    }
    pub fn full(&self) -> bool {
        self.n >= 8191
    }
    pub unsafe fn key(&mut self, k: *const c_char) {
        dput!(self, " %s ", k);
    }
    /// A timer's time left, "-" when invalid.
    pub unsafe fn ti(&mut self, v: i32, comma: bool) {
        if v == i32::MIN {
            if comma {
                dput!(self, "-,");
            } else {
                dput!(self, "-");
            }
        } else if comma {
            dput!(self, "%d,", v);
        } else {
            dput!(self, "%d", v);
        }
    }
    pub unsafe fn fl(&mut self, v: *const f32, k: usize) {
        for j in 0..k {
            let x = *v.add(j) as f64;
            if j + 1 < k {
                dput!(self, "%.9g,", x);
            } else {
                dput!(self, "%.9g", x);
            }
        }
    }
    pub unsafe fn write(&self, f: *mut File) {
        fputs(self.b.as_ptr() as *const c_char, f);
        fputc(b'\n' as c_int, f);
    }
}


/// fprintf(f, fmt, ...): formatted with vsnprintf (the same family), then written. Lines here are short; 4096 bytes.
macro_rules! fpr {
    ($f:expr, $fmt:literal $(, $a:expr)* $(,)?) => {{
        let mut b = [0 as core::ffi::c_char; 4096];
        let k = $crate::harness::sys::harness_fmt_c99(b.as_mut_ptr(), 4096, $crate::harness::sys::cs!($fmt) $(, $a)*);
        if k >= 0 && (k as usize) < 4096 {
            $crate::harness::sys::fputs(b.as_ptr(), $f);
        }
    }};
}

// ---- the trace's own state ----
pub const SV_B: i32 = 0;
pub const SV_I: i32 = 1;
pub const SV_F: i32 = 2;
pub const SV_T: i32 = 3;
pub const SV_P: i32 = 4;
pub const SV_S: i32 = 5;

#[repr(C)]
pub struct ScriptVar {
    pub unit: *const c_char,
    pub name: *const c_char,
    pub p: *const u8,
    pub kind: i32,
    pub size: i32,
}
const _: () = assert!(core::mem::size_of::<ScriptVar>() == 32);

extern "C" {
    static rs_harness_script_vars_p: *const ScriptVar;
    static rs_harness_script_var_count: c_int;
}
// The C++ trace's script call log, which RustHarness=2 reads (no C++ trace in the --retire harness exe).
#[cfg(not(feature = "retired_harness"))]
extern "C" {
    static harness_script_call_log: *mut [c_char; 40];
    static harness_script_call_n: *mut c_int;
}
// The rand log: this side's own since round 15 (repro_host/rand.rs), under RustHarness=2 beside the C++'s.
#[cfg(feature = "repro_host")]
use crate::repro_host::rand as rand_log;
#[cfg(not(feature = "repro_host"))]
mod rand_log {
    use core::ffi::c_int;
    extern "C" {
        static harness_rand_log: *mut [u32; 3];
        static harness_rand_log_n: *mut c_int;
        static harness_rand_log_tid: *mut u32;
    }
    pub unsafe fn log_start() {
        if *harness_rand_log_tid == 0 {
            *harness_rand_log_tid = super::GetCurrentThreadId();
        }
    }
    pub fn log_count() -> c_int {
        unsafe { *harness_rand_log_n }
    }
    pub unsafe fn log_entry(i: usize) -> [u32; 3] {
        *harness_rand_log.add(i)
    }
    pub fn log_reset() {
        unsafe { *harness_rand_log_n = 0 }
    }
}

const SCRIPT_CALL_LOG: usize = 32;
// Fixed bounds for the C++'s array sizes (checked against the constants at start).
const MAX_SO: usize = 256;
const MAX_TRIG: usize = 64;
const MAX_CSO: usize = 64;
const MAX_LEVELS: usize = 64;

pub struct Trace {
    pub file: *mut File,
    pub on: bool,
    pub every: i32,
    pub from: i32,
    pub to: i32,
    pub last: i32,
    pub rand: bool,
    pub scripts: bool,
    pub dual: bool,
    pub path: [u8; MAX_PATH],
    // the script call log of RustHarness=1 (in 2 the C++'s is read)
    pub call_log: [[u8; 40]; SCRIPT_CALL_LOG],
    pub call_n: i32,
    pub real_use: usize,
    pub real_action: usize,
    // the per-frame events' snapshot
    pub snap_valid: bool,
    pub snap_vars: [u8; 4096],
    pub snap_trig_flags: [u32; MAX_TRIG],
    pub snap_trig_status: [i32; MAX_TRIG],
    pub snap_trig_count: i32,
    pub snap_exit: usize,
    pub snap_cs: i32,
    pub snap_shot: i32,
    pub snap_pending: i32,
    pub snap_hook: i32,
    pub snap_conv: i32,
    pub snap_level: i32,
    pub snap_cscript: [u8; 0x24],
    pub snap_so: [i32; MAX_SO],
    pub snap_cso: [i32; MAX_CSO],
    pub snap_lvl: [*mut u8; MAX_LEVELS],
    pub snap_lvl_size: [i32; MAX_LEVELS],
    // the cost comment
    pub qpf: i64,
    pub ticks: i64,
    pub ticks_max: i64,
    pub ticks_n: i32,
}

pub static mut T: Trace = Trace {
    file: core::ptr::null_mut(),
    on: false,
    every: 60,
    from: -1,
    to: -1,
    last: 0,
    rand: false,
    scripts: false,
    dual: false,
    path: [0; MAX_PATH],
    call_log: [[0; 40]; SCRIPT_CALL_LOG],
    call_n: 0,
    real_use: 0,
    real_action: 0,
    snap_valid: false,
    snap_vars: [0; 4096],
    snap_trig_flags: [0; MAX_TRIG],
    snap_trig_status: [0; MAX_TRIG],
    snap_trig_count: 0,
    snap_exit: 0,
    snap_cs: 0,
    snap_shot: 0,
    snap_pending: 0,
    snap_hook: 0,
    snap_conv: 0,
    snap_level: 0,
    snap_cscript: [0; 0x24],
    snap_so: [0; MAX_SO],
    snap_cso: [0; MAX_CSO],
    snap_lvl: [core::ptr::null_mut(); MAX_LEVELS],
    snap_lvl_size: [0; MAX_LEVELS],
    qpf: 0,
    ticks: 0,
    ticks_max: 0,
    ticks_n: 0,
};

// ---- small readers ----
#[inline(always)]
unsafe fn ticker() -> i32 {
    gi(G_TICKER)
}
/// A GameTimer's time left (INT_MIN invalid).
#[inline(always)]
pub unsafe fn trem(value: i32) -> i32 {
    if value == -1 {
        i32::MIN
    } else {
        value.wrapping_sub(ticker())
    }
}
/// The item type's index in item_types, -1 without one.
pub unsafe fn item_type_index(it: *const u8) -> i32 {
    if it.is_null() {
        return -1;
    }
    let t = rp(it, II_TYPE);
    if t.is_null() {
        return -1;
    }
    ((t as isize - ga(G_ITEM_TYPES) as isize) / v(S_ITEM_TYPE) as isize) as i32
}
unsafe fn charges(it: *const u8) -> i32 {
    if it.is_null() {
        0
    } else {
        ri(it, II_CHARGES)
    }
}
#[inline(always)]
unsafe fn ld_i(p: *const u8) -> i32 {
    (p as *const i32).read_unaligned()
}
/// The living list: (first, sentinel).
pub unsafe fn living_first() -> (*mut u8, *mut u8) {
    let s = ga(G_LIVING_LIST);
    (rp(s, CH_LIVE_NEXT), s)
}
pub unsafe fn obj_first() -> (*mut u8, *mut u8) {
    let s = ga(G_OBJ_ACTIVE_LIST);
    (rp(s, OB_NEXT), s)
}

// ---- the hashes ----
unsafe fn hash_ai(h: &mut Fnv, o: *const u8) {
    h.i(ri(o, CH_HANDLE));
    for f in [AI_MODE, AI_SUBMODE, AI_PREV_MODE, AI_PREV_SUBMODE, AI_PENDING_MODE, AI_PENDING_SUBMODE, AI_COMBAT_STYLE,
              AI_PRIORITY] {
        h.i(ri(o, f));
    }
    h.u(ru(o, AI_FLAGS));
    h.i(ri(o, AI_TARGET));
    h.i(ri(o, AI_PREV_TARGET));
    h.fs(fptr(o, AI_APPROACH_POS), 3);
    h.i(ri(o, AI_APPROACH_LAYER));
    h.f(rf(o, AI_ATTACK_RANGE));
    h.i(ri(o, AI_UNK48));
    h.fs(fptr(o, AI_CAST_POINT), 3);
    h.i(ri(o, AI_CAST_ARG));
    h.f(rf(o, AI_WANDER_RADIUS));
    for f in [AI_UNK7C, AI_MODE_TARGET, AI_CUR_GOAL, AI_EMERGE_MOVE, AI_DISABLE_MS, AI_PATH_STARTED, AI_PATH_STEP] {
        h.i(ri(o, f));
    }
    h.u(ru(o, AI_PATH_FLAGS));
    h.fs(fptr(o, AI_PATH_START), 3);
    for f in AI_TIMERS {
        h.i(trem(ri(o, f)));
    }
    let g0 = at(o, AI_GOALS);
    for g in 0..5 {
        let q = g0.add(g * v(S_AI_GOAL) as usize);
        h.i(ri(q, GOAL_TYPE));
        h.u(ru(q, GOAL_FLAGS));
        h.i(ri(q, GOAL_ID));
        h.f(rf(q, GOAL_TIME));
        h.i(ri(q, GOAL_PRIORITY));
        h.fs(fptr(q, GOAL_POS), 3);
        h.i(ri(q, GOAL_LAYER));
        h.i(ri(q, GOAL_SPELL));
        h.i(ri(q, GOAL_TARGET));
        h.f(rf(q, GOAL_ARG));
    }
    let users = at(o, AI_ATTACK_POINT_USERS);
    let us = d(AI_ATTACK_POINT_USERS).size as usize;
    for s in 0..8 {
        h.i(load(users.add(s * us), AI_ATTACK_POINT_USERS) as i32);
    }
}
const AI_TIMERS: [usize; 11] = [AI_TIMER, AI_TIMER30, AI_TIMER3C, AI_TIMER40, AI_TIMER44, AI_TIMER19C, AI_DISABLE_TIMER,
                                AI_PERCEPTION_TIMER, AI_TIMER224, AI_PATH_TIMER_A, AI_PATH_TIMER_B];

unsafe fn combat_timer(o: *const u8) -> i32 {
    let t = ri(o, CB_TIMER);
    if t == -1 {
        i32::MIN
    } else {
        t.wrapping_sub(ticker())
    }
}

unsafe fn hash_combat(h: &mut Fnv, o: *const u8) {
    h.i(ri(o, CH_HANDLE));
    h.i(ri(o, CB_TARGET));
    h.i(combat_timer(o));
    h.i(ri(o, CB_STATE));
    h.i(ri(o, CB_MOVE_VARIANT));
    h.u(ru(o, CB_CHAIN_LEARN));
    h.i(ri(o, CB_CHAIN_COUNT));
    h.i(ri(o, CB_CHAIN_INDEX));
    h.i(ri(o, CB_LAST_CHAIN_SKILL));
    h.u(ru(o, CB_ATTACK_TURN));
    h.i(ri(o, CB_ANIM));
    h.i(ri(o, CB_CHAIN_SKILL));
    h.i(ri(o, CB_SKILL));
    h.i(ri(o, CB_HITS));
    h.i(ri(o, CB_FLINCH_ANIM));
    h.f(rf(o, CB_POS_MOD));
    h.f(rf(o, CB_COOLDOWN));
    h.u(ru(o, CB_BACKSTAB_FULL));
    h.i(ri(o, CH_LEVEL));
    h.i(ri(o, CH_XP));
    h.i(ri(o, CH_TEAM));
    h.f(rf(o, CH_BASE_MAX_HP));
    h.i(ri(o, CH_BASE_MAX_AP));
    h.u(ru(o, CH_HIT_BY_PARTY));
}

#[inline(always)]
unsafe fn status_at(o: *const u8, s: usize) -> *mut u8 {
    at(o, CH_STATUS).add(s * v(S_STATUS) as usize)
}

unsafe fn status_spell(e: *const u8) -> i32 {
    if ri(e, ST_KIND) == 1 {
        item_type_index(rp(e, ST_ITEM))
    } else {
        ri(e, ST_SPELL)
    }
}

unsafe fn hash_status(h: &mut Fnv, o: *const u8) {
    h.i(ri(o, CH_HANDLE));
    for s in 0..v(K_NUM_STATUS) as usize {
        let e = status_at(o, s);
        let kind = ri(e, ST_KIND);
        h.i(kind);
        if kind == -1 {
            continue;
        }
        h.i(trem(ri(e, ST_TIMER)));
        h.i(ri(e, ST_FX));
        h.i(ri(e, ST_SOURCE));
        h.i(status_spell(e));
        h.i(trem(ri(e, ST_TICK_TIMER)));
        h.i(ri(e, ST_TICK_MS));
        h.f(rf(e, ST_VALUE));
    }
    h.i(trem(ri(o, CH_TIMER2EC)));
}

#[inline(always)]
unsafe fn elem(arr: *const u8, stride_field: usize, k: usize) -> *mut u8 {
    (arr as *mut u8).add(k * v(stride_field) as usize)
}

unsafe fn hash_spells(h: &mut Fnv) {
    let sm = ga(G_SPELL_MISSILES);
    for m in 0..v(K_MAX_SPELL_MISSILES) as usize {
        let s = elem(sm, S_SPELL_MISSILE, m);
        let hd = ri(s, SM_HANDLE);
        h.i(hd);
        if hd != -1 {
            h.fs(fptr(s, SM_POS), 3);
            h.fs(fptr(s, SM_ORIENT), 9);
        }
    }
    let se = ga(G_SPELL_EFFECTS);
    for e in 0..v(K_MAX_SPELL_EFFECTS) as usize {
        let p = elem(se, S_SPELL_EFFECT, e);
        if harness_bits(0, p) != 0 {
            h.bytes(p, v(S_SPELL_EFFECT) as usize);
        }
    }
    let ct = ga(G_CAST_TRACKS);
    for t in 0..v(K_MAX_CAST_TRACKS) as usize {
        let p = elem(ct, S_CAST_TRACK, t);
        h.i(ri(p, CTR_SPELL));
        h.i(ri(p, CTR_HANDLE));
        h.f(rf(p, CTR_TIME));
    }
    let sc = ga(G_SPELL_COOLDOWNS);
    for c in 0..v(K_MAX_SPELL_COOLDOWNS) as usize {
        let p = elem(sc, S_SPELL_COOLDOWN, c);
        if ri(p, SC_HANDLE) != -1 {
            h.i(ri(p, SC_HANDLE));
            h.i(ri(p, SC_SPELL));
            h.i(trem(ri(p, SC_TIMER)));
        }
    }
    let gt = ga(G_SPELL_GLOBAL_TIMERS);
    for g in 0..108 {
        h.i(trem(ri(elem(gt, S_GAMETIMER, g), GT_VALUE)));
    }
}

unsafe fn hash_inventory(h: &mut Fnv) {
    h.i(gi(G_PARTY_GOLD));
    let n = gi(G_PARTY_INV_COUNT);
    h.i(n);
    let inv = ga(G_PARTY_INV);
    let mut k = 0;
    while k < n && k < 521 {
        let e = elem(inv, S_PARTY_INV, k as usize);
        h.i(ri(e, PI_COUNT));
        let it = rp(e, PI_ITEM);
        h.i(item_type_index(it));
        h.i(charges(it));
        k += 1;
    }
    let (mut o, s) = living_first();
    while !o.is_null() && o != s {
        if ri(o, CH_TYPE) == 7 {
            h.i(ri(o, CH_HANDLE));
            let eq = at(o, CH_EQUIPMENT);
            for sl in 0..10 {
                let it = *(eq as *const *const u8).add(sl);
                h.i(item_type_index(it));
                h.i(charges(it));
            }
        }
        o = rp(o, CH_LIVE_NEXT);
    }
}

#[inline(always)]
unsafe fn sg_level(l: usize) -> *mut u8 {
    elem(at(ga(G_SAVEGAME), SG_LEVELS), S_SG_LEVEL, l)
}
#[inline(always)]
unsafe fn sg_conv(l: usize, s: usize) -> *mut u8 {
    let slots = v(K_SG_NUM_SLOTS) as usize;
    elem(at(ga(G_SAVEGAME), SG_CONVERSATIONS), S_SG_SECTION, l * slots + s)
}
unsafe fn sg_visit(l: usize) -> Option<i32> {
    let vc = rp(ga(G_SAVEGAME), SG_VISIT_COUNTS);
    if vc.is_null() {
        None
    } else {
        Some(*(vc as *const i32).add(l))
    }
}
unsafe fn section_blob(h: &mut Fnv, s: *const u8) {
    let data = rp(s, SS_DATA);
    let size = ri(s, SS_SIZE);
    if !data.is_null() && size > 0 {
        h.blob(data, size as usize);
    }
}

unsafe fn hash_story(h: &mut Fnv) {
    let sg = ga(G_SAVEGAME);
    for l in 0..v(K_SG_NUM_LEVELS) as usize {
        if let Some(n) = sg_visit(l) {
            h.i(n);
        }
        let ld = sg_level(l);
        let data = rp(ld, LD_DATA);
        let size = ri(ld, LD_SIZE);
        if !data.is_null() && size > 0 {
            h.blob(data, size as usize);
        }
        for s in 0..v(K_SG_NUM_SLOTS) as usize {
            section_blob(h, sg_conv(l, s));
        }
    }
    for f in [SG_QUEST_FLAGS, SG_TWO_STAGE, SG_LEVEL_ITEM_HASHES, SG_MAP_LABELS] {
        section_blob(h, at(sg, f));
    }
    h.i(gi(G_CUR_LEVEL_INDEX));
    for f in [G_FLECE_JOINED, G_JEKHAR_JOINED, G_ROSALIND_JOINED, G_LS_EVENT_ACTIVE, G_EXIT_BLOCK_FLAGS, G_GAME_FROZEN] {
        h.u(gu(f));
    }
}

#[inline(always)]
unsafe fn script_object(k: usize) -> *mut u8 {
    elem(ga(G_SCRIPT_OBJECTS), S_SCRIPT_OBJECT, k)
}
#[inline(always)]
unsafe fn cs_script_object(k: usize) -> *mut u8 {
    elem(ga(G_CS_SCRIPT_OBJECTS), S_SCRIPT_OBJECT, k)
}
#[inline(always)]
unsafe fn trigger(t: usize) -> *mut u8 {
    elem(ga(G_TRIGGERS), S_TRIGGER, t)
}
#[inline(always)]
unsafe fn door(k: usize) -> *mut u8 {
    elem(gp(G_DOORS), S_DOOR, k)
}
#[inline(always)]
unsafe fn lobj_at(k: usize) -> *mut u8 {
    elem(gp(G_LOBJS), S_LOBJ, k)
}
unsafe fn so_count() -> i32 {
    gi(G_SO_COUNT)
}
fn min_count(n: i32, max: i64) -> usize {
    if n <= 0 {
        0
    } else if (n as i64) < max {
        n as usize
    } else {
        max as usize
    }
}

unsafe fn hash_level(h: &mut Fnv) {
    let n = so_count();
    h.i(n);
    for k in 0..min_count(n, v(K_MAX_SCRIPT_OBJECTS)) {
        let so = script_object(k);
        let em = ri(so, SO_END_MODE);
        if em == -1 {
            continue;
        }
        h.i(k as i32);
        h.i(em);
        h.i(ri(so, SO_NUM_ACTIONS));
        h.i(ri(so, SO_CUR_ACTION));
        h.i(ri(so, SO_HANDLE));
        h.u(ru(so, SO_SUSPENDED));
        h.u(ru(so, SO_HIDDEN));
        h.i(ri(so, SO_TRIGGER_LEVEL));
        h.i(trem(ri(so, SO_TIMER)));
    }
    for t in 0..min_count(gi(G_TRIGGER_COUNT), v(K_MAX_TRIGGERS)) {
        h.u(ru(trigger(t), TR_FLAGS));
    }
    let nd = gi(G_NUM_DOORS);
    let nl = gi(G_NUM_LOBJS);
    let mut k = 0;
    while k < nd {
        let dr = door(k as usize);
        h.u(ru(dr, DR_STATE));
        h.i(trem(ri(dr, DR_TIMER)));
        h.f(rf(dr, DR_LOCK));
        let li = ri(dr, DR_LOBJ_INDEX);
        if li >= 0 && li < nl {
            let lo = lobj_at(li as usize);
            h.fs(fptr(lo, LO_CENTRE), 3);
            h.fs(fptr(lo, LO_ORIENT), 9);
        }
        k += 1;
    }
    let mut k = 0;
    while k < nl {
        h.u(ru(lobj_at(k as usize), LO_FLAGS));
        k += 1;
    }
}

unsafe fn hash_camera_ext(h: &mut Fnv) {
    let c = ga(G_CAMERA);
    h.i(ri(c, CA_MODE));
    h.i(ri(c, CA_PREV_MODE));
    h.u(ru(c, CA_FLAGS));
    h.u(ru(c, CA_NUM_SAVED_STATES));
    h.i(!rp(c, CA_SEQUENCE).is_null() as i32);
    h.fs(fptr(c, CA_LOOK_AT), 3);
    h.i(ri(c, CA_ORIENT_MODE));
    for f in CAMERA_VIEW {
        h.f(rf(c, f));
    }
    h.fs(fptr(c, CA_EYE_POS), 3);
    h.fs(fptr(c, CA_EYE_ORIENT), 9);
    h.fs(fptr(c, CA_VIEW_POS), 3);
    h.fs(fptr(c, CA_VIEW_ORIENT), 9);
    h.fs(fptr(c, CA_HEIGHT), 2);
    h.fs(fptr(c, CA_EYE_VELOCITY), 3);
    h.i(ri(c, CA_HISTORY_INDEX));
    h.i(ri(c, CA_HISTORY_COUNT));
    h.i(trem(ri(c, CA_AUTO_VIEW_TIMER)));
    h.u(ru(c, CA_ENEMY_NEAR));
    h.f(rf(c, CA_INPUT_YAW));
    h.f(rf(c, CA_INPUT_ZOOM));
}
const CAMERA_VIEW: [usize; 11] = [CA_YAW, CA_ZOOM, CA_ELEVATION, CA_FOV, CA_DISTANCE, CA_LOOK_HEIGHT, CA_EYE_OFFSET,
                                  CA_EYE_OFFSET_WANTED, CA_SAVED_ZOOM, CA_ZOOM_HIGH, CA_ZOOM_LOW];

unsafe fn hash_character(h: &mut Fnv, o: *const u8) {
    h.i(ri(o, CH_HANDLE));
    h.i(ri(o, CH_TYPE));
    h.s(rs(o, CH_NAME));
    h.fs(fptr(o, CH_POS), 3);
    h.fs(fptr(o, CH_ORIENT), 9);
    h.f(rf(o, CH_HP));
    h.i(ri(o, CH_AP));
    h.u(ru(o, CH_FLAGS));
    h.i(ri(o, CH_LAYER));
    h.i(ri(o, CH_CUR_ANIM));
    h.i(ri(o, AI_MODE));
    h.i(ri(o, AI_SUBMODE));
    h.i(ri(o, AI_TARGET));
    h.fs(fptr(o, AI_TRAVEL_DEST), 3);
    h.fs(fptr(o, CH_VELOCITY), 3);
    h.f(rf(o, CH_FORWARD_SPEED));
    h.u(ru(o, CH_OBJ_FLAGS));
}

/// A name for a dump: spaces as '_', at most 31 bytes, "-" when empty.
pub unsafe fn dump_name(dst: &mut [u8], src: *const c_char) {
    let n = dst.len();
    let mut k = 0;
    if !src.is_null() {
        while *src.add(k) != 0 && k + 1 < n && k < 31 {
            let c = *src.add(k) as u8;
            dst[k] = if c == b' ' { b'_' } else { c };
            k += 1;
        }
    }
    if k == 0 {
        dst[0] = b'-';
        k = 1;
    }
    dst[k] = 0;
}

/// " %.9g" per float with _snprintf (the same truncation arithmetic as repro.cpp's dump_floats).
unsafe fn dump_floats(dst: &mut [u8], v: *const f32, count: usize) {
    let n = dst.len();
    let mut len: usize = 0;
    dst[0] = 0;
    let mut i = 0;
    while i < count && len < n {
        let k = harness_fmt_ms(dst.as_mut_ptr().add(len) as *mut c_char, n - len, cs!(" %.9g"), *v.add(i) as f64);
        len = len.wrapping_add(k as isize as usize);
        i += 1;
    }
}

unsafe fn dump_ai(f: *mut File, frame: i32, o: *const u8) {
    let mut dl = DLine::new();
    let d = &mut dl;
    dput!(d, "D %d A %d", frame, ri(o, CH_HANDLE));
    d.key(cs!("modes"));
    dput!(d, "%d,%d,%d,%d,%d,%d", ri(o, AI_MODE), ri(o, AI_SUBMODE), ri(o, AI_PREV_MODE), ri(o, AI_PREV_SUBMODE),
          ri(o, AI_PENDING_MODE), ri(o, AI_PENDING_SUBMODE));
    d.key(cs!("style"));
    dput!(d, "%d", ri(o, AI_COMBAT_STYLE));
    d.key(cs!("prio"));
    dput!(d, "%d", ri(o, AI_PRIORITY));
    d.key(cs!("aiflags"));
    dput!(d, "%x", ru(o, AI_FLAGS));
    d.key(cs!("targets"));
    dput!(d, "%d,%d,%d,%d", ri(o, AI_TARGET), ri(o, AI_PREV_TARGET), ri(o, AI_MODE_TARGET), ri(o, AI_UNK7C));
    d.key(cs!("approach"));
    d.fl(fptr(o, AI_APPROACH_POS), 3);
    dput!(d, ",%d", ri(o, AI_APPROACH_LAYER));
    d.key(cs!("range"));
    dput!(d, "%.9g", rf(o, AI_ATTACK_RANGE) as f64);
    d.key(cs!("cast"));
    d.fl(fptr(o, AI_CAST_POINT), 3);
    dput!(d, ",%d", ri(o, AI_CAST_ARG));
    d.key(cs!("misc"));
    dput!(d, "%d,%.9g,%d,%d,%d", ri(o, AI_UNK48), rf(o, AI_WANDER_RADIUS) as f64, ri(o, AI_EMERGE_MOVE),
          ri(o, AI_DISABLE_MS), ri(o, AI_CUR_GOAL));
    d.key(cs!("path"));
    dput!(d, "%d,%d,%x,", ri(o, AI_PATH_STARTED), ri(o, AI_PATH_STEP), ru(o, AI_PATH_FLAGS));
    d.fl(fptr(o, AI_PATH_START), 3);
    d.key(cs!("timers"));
    for (k, f) in AI_TIMERS.iter().enumerate() {
        d.ti(trem(ri(o, *f)), k < 10);
    }
    let g0 = at(o, AI_GOALS);
    for g in 0..5 {
        let q = g0.add(g * v(S_AI_GOAL) as usize);
        dput!(d, " goal%d %d,%x,%d,%.9g,%d,", g as c_int, ri(q, GOAL_TYPE), ru(q, GOAL_FLAGS), ri(q, GOAL_ID),
              rf(q, GOAL_TIME) as f64, ri(q, GOAL_PRIORITY));
        d.fl(fptr(q, GOAL_POS), 3);
        dput!(d, ",%d,%d,%d,%.9g", ri(q, GOAL_LAYER), ri(q, GOAL_SPELL), ri(q, GOAL_TARGET), rf(q, GOAL_ARG) as f64);
    }
    d.key(cs!("slots"));
    let users = at(o, AI_ATTACK_POINT_USERS);
    let us = d_size(AI_ATTACK_POINT_USERS);
    for s in 0..8 {
        let x = load(users.add(s * us), AI_ATTACK_POINT_USERS) as i32;
        if s < 7 {
            dput!(d, "%d,", x);
        } else {
            dput!(d, "%d", x);
        }
    }
    d.key(cs!("combat"));
    dput!(d, "%d,", ri(o, CB_TARGET));
    d.ti(combat_timer(o), true);
    dput!(d, "%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%.9g,%.9g,%d", ri(o, CB_STATE), ri(o, CB_MOVE_VARIANT),
          ru(o, CB_CHAIN_LEARN), ri(o, CB_CHAIN_COUNT), ri(o, CB_CHAIN_INDEX), ri(o, CB_LAST_CHAIN_SKILL),
          ru(o, CB_ATTACK_TURN), ri(o, CB_ANIM), ri(o, CB_CHAIN_SKILL), ri(o, CB_SKILL), ri(o, CB_HITS),
          ri(o, CB_FLINCH_ANIM), rf(o, CB_POS_MOD) as f64, rf(o, CB_COOLDOWN) as f64, ru(o, CB_BACKSTAB_FULL));
    d.key(cs!("stats"));
    dput!(d, "%d,%d,%d,%.9g,%d,%d", ri(o, CH_LEVEL), ri(o, CH_XP), ri(o, CH_TEAM), rf(o, CH_BASE_MAX_HP) as f64,
          ri(o, CH_BASE_MAX_AP), ru(o, CH_HIT_BY_PARTY));
    for s in 0..v(K_NUM_STATUS) as usize {
        let e = status_at(o, s);
        let kind = ri(e, ST_KIND);
        if kind == -1 {
            continue;
        }
        dput!(d, " status%d %d,", s as c_int, kind);
        d.ti(trem(ri(e, ST_TIMER)), true);
        dput!(d, "%d,%d,%d,", ri(e, ST_FX), ri(e, ST_SOURCE), status_spell(e));
        d.ti(trem(ri(e, ST_TICK_TIMER)), true);
        dput!(d, "%d,%.9g", ri(e, ST_TICK_MS), rf(e, ST_VALUE) as f64);
    }
    d.key(cs!("aptimer"));
    d.ti(trem(ri(o, CH_TIMER2EC)), false);
    if ri(o, CH_TYPE) == 7 {
        d.key(cs!("equip"));
        let eq = at(o, CH_EQUIPMENT);
        for s in 0..10 {
            let it = *(eq as *const *const u8).add(s);
            if s < 9 {
                dput!(d, "%d/%d,", item_type_index(it), charges(it));
            } else {
                dput!(d, "%d/%d", item_type_index(it), charges(it));
            }
        }
    }
    d.write(f);
}
#[inline(always)]
unsafe fn d_size(i: usize) -> usize {
    d(i).size as usize
}

unsafe fn dump_world(f: *mut File, frame: i32) {
    // M: spells in flight and spell timers
    {
        let mut dl = DLine::new();
        let d = &mut dl;
        dput!(d, "D %d M", frame);
        let sm = ga(G_SPELL_MISSILES);
        for m in 0..v(K_MAX_SPELL_MISSILES) as usize {
            let s = elem(sm, S_SPELL_MISSILE, m);
            if ri(s, SM_HANDLE) != -1 {
                dput!(d, " missile%d %d,", m as c_int, ri(s, SM_HANDLE));
                d.fl(fptr(s, SM_POS), 3);
            }
        }
        let se = ga(G_SPELL_EFFECTS);
        let ds = d_size(SE_DATA);
        for e in 0..v(K_MAX_SPELL_EFFECTS) as usize {
            let p = elem(se, S_SPELL_EFFECT, e);
            if harness_bits(0, p) != 0 {
                dput!(d, " spfx%d %d", e as c_int, harness_bits(1, p));
                let data = at(p, SE_DATA);
                for k in 0..12 {
                    dput!(d, ",%x", load(data.add(k * ds), SE_DATA) as u32);
                }
            }
        }
        let ct = ga(G_CAST_TRACKS);
        for t in 0..v(K_MAX_CAST_TRACKS) as usize {
            let p = elem(ct, S_CAST_TRACK, t);
            if ri(p, CTR_SPELL) != -1 {
                dput!(d, " track%d %d,%d,%.9g", t as c_int, ri(p, CTR_SPELL), ri(p, CTR_HANDLE), rf(p, CTR_TIME) as f64);
            }
        }
        let sc = ga(G_SPELL_COOLDOWNS);
        for c in 0..v(K_MAX_SPELL_COOLDOWNS) as usize {
            let p = elem(sc, S_SPELL_COOLDOWN, c);
            if ri(p, SC_HANDLE) != -1 {
                dput!(d, " cool%d %d,%d,", c as c_int, ri(p, SC_HANDLE), ri(p, SC_SPELL));
                d.ti(trem(ri(p, SC_TIMER)), false);
            }
        }
        let gt = ga(G_SPELL_GLOBAL_TIMERS);
        for g in 0..108 {
            let t = ri(elem(gt, S_GAMETIMER, g), GT_VALUE);
            if t != -1 {
                dput!(d, " gtimer%d ", g as c_int);
                d.ti(trem(t), false);
            }
        }
        d.write(f);
    }
    // I: the party inventory and gold
    {
        let mut dl = DLine::new();
        let d = &mut dl;
        let n = gi(G_PARTY_INV_COUNT);
        dput!(d, "D %d I gold %d items %d", frame, gi(G_PARTY_GOLD), n);
        let inv = ga(G_PARTY_INV);
        let mut k = 0;
        while k < n && k < 521 {
            let e = elem(inv, S_PARTY_INV, k as usize);
            let it = rp(e, PI_ITEM);
            dput!(d, " inv%d %d,%d,%d", k, ri(e, PI_COUNT), item_type_index(it), charges(it));
            k += 1;
        }
        d.write(f);
    }
    // S: the story state
    {
        let sg = ga(G_SAVEGAME);
        let mut dl = DLine::new();
        let d = &mut dl;
        let cur = gi(G_CUR_LEVEL_INDEX);
        dput!(d, "D %d S level %d joined %d,%d,%d event %d exitblock %x frozen %d", frame, cur, gu(G_FLECE_JOINED),
              gu(G_JEKHAR_JOINED), gu(G_ROSALIND_JOINED), gu(G_LS_EVENT_ACTIVE), gu(G_EXIT_BLOCK_FLAGS),
              gu(G_GAME_FROZEN));
        let nlev = v(K_SG_NUM_LEVELS) as i32;
        if cur >= 0 && cur < nlev {
            let ld = sg_level(cur as usize);
            let data = rp(ld, LD_DATA);
            let size = ri(ld, LD_SIZE);
            if !data.is_null() && size > 0 {
                let num_flags = ru(ld, LD_NUM_FLAGS);
                let num_bits = ru(ld, LD_NUM_BITS);
                let num_ints = ri(ld, LD_NUM_INTS);
                let num_floats = ri(ld, LD_NUM_FLOATS);
                let nfb = num_flags.wrapping_add(7) / 8;
                dput!(d, " curflags ");
                let mut k = 0u32;
                while k < nfb && k < 256 {
                    dput!(d, "%02x", *data.add(k as usize) as c_int);
                    k += 1;
                }
                let vars = (num_flags.wrapping_add(num_bits).wrapping_add(7) / 8) as usize;
                let iv = data.add(vars);
                dput!(d, " curints");
                let mut k = 0;
                while k < num_ints && k < 64 {
                    let x = ld_i(iv.add(4 * k as usize));
                    if k != 0 {
                        dput!(d, ",%d", x);
                    } else {
                        dput!(d, " %d", x);
                    }
                    k += 1;
                }
                if num_ints == 0 {
                    dput!(d, " -");
                }
                let fv = iv.offset(4 * num_ints as isize);
                dput!(d, " curfloats");
                let mut k = 0;
                while k < num_floats && k < 64 {
                    let x = (fv.add(4 * k as usize) as *const f32).read_unaligned() as f64;
                    if k != 0 {
                        dput!(d, ",%.9g", x);
                    } else {
                        dput!(d, " %.9g", x);
                    }
                    k += 1;
                }
                if num_floats == 0 {
                    dput!(d, " -");
                }
            }
        }
        for l in 0..nlev as usize {
            let mut h = Fnv::new();
            let ld = sg_level(l);
            let data = rp(ld, LD_DATA);
            let size = ri(ld, LD_SIZE);
            if !data.is_null() && size > 0 {
                h.blob(data, size as usize);
            }
            for s in 0..v(K_SG_NUM_SLOTS) as usize {
                section_blob(&mut h, sg_conv(l, s));
            }
            dput!(d, " lvl%d %d,%08x", l as c_int, sg_visit(l).unwrap_or(0), h.h as u32);
        }
        let q = at(sg, SG_QUEST_FLAGS);
        let qd = rp(q, SS_DATA);
        let qs = ri(q, SS_SIZE);
        if !qd.is_null() && qs > 0 {
            dput!(d, " quests ");
            let mut k = 0;
            while k < qs && k < 64 {
                dput!(d, "%02x", *qd.add(k as usize) as c_int);
                k += 1;
            }
        }
        let mut h2 = Fnv::new();
        section_blob(&mut h2, at(sg, SG_TWO_STAGE));
        dput!(d, " twostage %016llx", h2.h);
        d.write(f);
    }
    // P: the level's script objects
    for k in 0..min_count(so_count(), v(K_MAX_SCRIPT_OBJECTS)) {
        let so = script_object(k);
        if ri(so, SO_END_MODE) == -1 {
            continue;
        }
        let mut dl = DLine::new();
        let d = &mut dl;
        dput!(d, "D %d P %d handle %d endmode %d action %d,%d susp %d hidden %d trig %d,", frame, k as c_int,
              ri(so, SO_HANDLE), ri(so, SO_END_MODE), ri(so, SO_CUR_ACTION), ri(so, SO_NUM_ACTIONS),
              ri(so, SO_SUSPENDED), ri(so, SO_HIDDEN), ri(so, SO_TRIGGER_LEVEL));
        d.ti(trem(ri(so, SO_TIMER)), false);
        d.write(f);
    }
    // V: doors, triggers, shown level objects
    {
        let mut dl = DLine::new();
        let d = &mut dl;
        dput!(d, "D %d V triggers", frame);
        let tc = gi(G_TRIGGER_COUNT);
        for t in 0..min_count(tc, v(K_MAX_TRIGGERS)) {
            let fl = ru(trigger(t), TR_FLAGS);
            if t != 0 {
                dput!(d, ",%x", fl);
            } else {
                dput!(d, " %x", fl);
            }
        }
        if tc == 0 {
            dput!(d, " -");
        }
        let nd = gi(G_NUM_DOORS);
        let nl = gi(G_NUM_LOBJS);
        let mut k = 0;
        while k < nd {
            let dr = door(k as usize);
            dput!(d, " door%d %x,", k, ru(dr, DR_STATE));
            d.ti(trem(ri(dr, DR_TIMER)), true);
            dput!(d, "%.9g", rf(dr, DR_LOCK) as f64);
            let li = ri(dr, DR_LOBJ_INDEX);
            if li >= 0 && li < nl {
                dput!(d, ",");
                d.fl(fptr(lobj_at(li as usize), LO_ORIENT), 9);
            }
            k += 1;
        }
        let mut lh = Fnv::new();
        let mut k = 0;
        while k < nl {
            lh.u(ru(lobj_at(k as usize), LO_FLAGS));
            k += 1;
        }
        dput!(d, " lobjflags %016llx", lh.h);
        d.write(f);
    }
    // C: the camera's own state
    {
        let c = ga(G_CAMERA);
        let mut dl = DLine::new();
        let d = &mut dl;
        dput!(d, "D %d C mode %d,%d flags %x states %u seq %d orientmode %d", frame, ri(c, CA_MODE),
              ri(c, CA_PREV_MODE), ru(c, CA_FLAGS), ru(c, CA_NUM_SAVED_STATES), !rp(c, CA_SEQUENCE).is_null() as c_int,
              ri(c, CA_ORIENT_MODE));
        d.key(cs!("view"));
        dput!(d, "%.9g,%.9g,%.9g,%.9g,%.9g,%.9g,%.9g,%.9g,%.9g,%.9g,%.9g", rf(c, CA_YAW) as f64, rf(c, CA_ZOOM) as f64,
              rf(c, CA_ELEVATION) as f64, rf(c, CA_FOV) as f64, rf(c, CA_DISTANCE) as f64,
              rf(c, CA_LOOK_HEIGHT) as f64, rf(c, CA_EYE_OFFSET) as f64, rf(c, CA_EYE_OFFSET_WANTED) as f64,
              rf(c, CA_SAVED_ZOOM) as f64, rf(c, CA_ZOOM_HIGH) as f64, rf(c, CA_ZOOM_LOW) as f64);
        d.key(cs!("lookat"));
        d.fl(fptr(c, CA_LOOK_AT), 3);
        d.key(cs!("eye"));
        d.fl(fptr(c, CA_EYE_POS), 3);
        d.key(cs!("eyeorient"));
        d.fl(fptr(c, CA_EYE_ORIENT), 9);
        d.key(cs!("viewpos"));
        d.fl(fptr(c, CA_VIEW_POS), 3);
        d.key(cs!("vieworient"));
        d.fl(fptr(c, CA_VIEW_ORIENT), 9);
        d.key(cs!("height"));
        d.fl(fptr(c, CA_HEIGHT), 2);
        d.key(cs!("eyevel"));
        d.fl(fptr(c, CA_EYE_VELOCITY), 3);
        d.key(cs!("history"));
        dput!(d, "%d,%d", ri(c, CA_HISTORY_INDEX), ri(c, CA_HISTORY_COUNT));
        d.key(cs!("autoview"));
        d.ti(trem(ri(c, CA_AUTO_VIEW_TIMER)), true);
        dput!(d, "%d", ru(c, CA_ENEMY_NEAR));
        d.key(cs!("input"));
        dput!(d, "%.9g,%.9g", rf(c, CA_INPUT_YAW) as f64, rf(c, CA_INPUT_ZOOM) as f64);
        d.write(f);
    }
}

// ---- StateTraceScripts ----
unsafe fn script_vars() -> &'static [ScriptVar] {
    let n = rs_harness_script_var_count;
    if n <= 0 || rs_harness_script_vars_p.is_null() {
        return &[];
    }
    core::slice::from_raw_parts(rs_harness_script_vars_p, n as usize)
}

/// A variable's comparable bytes: pointers and sound handles as set / not set.
unsafe fn sv_canon(v: &ScriptVar, out: &mut [u8; 512]) -> usize {
    if v.kind == SV_P {
        out[0] = !(v.p as *const *const u8).read_unaligned().is_null() as u8;
        return 1;
    }
    if v.kind == SV_S {
        out[0] = (ld_i(v.p) != -1) as u8;
        return 1;
    }
    let n = v.size as usize;
    core::ptr::copy_nonoverlapping(v.p, out.as_mut_ptr(), n);
    n
}

unsafe fn sv_format(d: &mut DLine, var: &ScriptVar, b: *const u8) {
    match var.kind {
        SV_B => {
            for k in 0..var.size as usize {
                dput!(d, "%d", (*b.add(k) != 0) as c_int);
            }
        }
        SV_I => {
            for k in 0..(var.size / 4) as usize {
                let x = ld_i(b.add(4 * k));
                if k != 0 {
                    dput!(d, ",%d", x);
                } else {
                    dput!(d, "%d", x);
                }
            }
        }
        SV_F => {
            for k in 0..(var.size / 4) as usize {
                let x = (b.add(4 * k) as *const f32).read_unaligned() as f64;
                if k != 0 {
                    dput!(d, ",%.9g", x);
                } else {
                    dput!(d, "%.9g", x);
                }
            }
        }
        SV_T => {
            let ts = v(S_GAMETIMER) as usize;
            for k in 0..var.size as usize / ts {
                if k != 0 {
                    dput!(d, ",");
                }
                d.ti(trem(ld_i(b.add(k * ts + off(GT_VALUE)))), false);
            }
        }
        SV_P | SV_S => {
            dput!(d, "%d", *b as c_int);
        }
        _ => {
            let mut h = Fnv::new();
            h.bytes(b, var.size as usize);
            dput!(d, "%016llx", h.h);
        }
    }
}

unsafe fn sv_hash(h: &mut Fnv, var: &ScriptVar) {
    let mut b = [0u8; 512];
    let n = sv_canon(var, &mut b);
    if var.kind == SV_T {
        let ts = v(S_GAMETIMER) as usize;
        for k in 0..var.size as usize / ts {
            h.i(trem(ld_i(var.p.add(k * ts + off(GT_VALUE)))));
        }
    } else {
        h.bytes(b.as_ptr(), n);
    }
}

// the script call log: this side's (RustHarness=1) or the C++'s (2)
unsafe fn call_n() -> i32 {
    #[cfg(not(feature = "retired_harness"))]
    if T.dual {
        return *harness_script_call_n;
    }
    T.call_n
}
unsafe fn call_entry(k: usize) -> *const c_char {
    #[cfg(not(feature = "retired_harness"))]
    if T.dual {
        return (*harness_script_call_log.add(k)).as_ptr();
    }
    T.call_log[k].as_ptr() as *const c_char
}

unsafe fn log_call(kind: &[u8], name: *const c_char) {
    let t = &mut T;
    if (t.call_n as usize) < SCRIPT_CALL_LOG {
        let mut nm = [0u8; 32];
        dump_name(&mut nm, name);
        let e = &mut t.call_log[t.call_n as usize];
        // _snprintf(e, 40, "%s:%s", kind, nm), cut to 39 and terminated
        let mut k = 0;
        for &c in kind.iter().chain([b':'].iter()).chain(nm.iter().take_while(|c| **c != 0)) {
            if k >= 39 {
                break;
            }
            e[k] = c;
            k += 1;
        }
        e[k] = 0;
        e[39] = 0;
    }
    t.call_n += 1;
}
extern "C" fn trace_use(name: *const c_char) -> c_char {
    unsafe {
        log_call(b"use", name);
        if T.real_use != 0 {
            let f: extern "C" fn(*const c_char) -> c_char = core::mem::transmute(T.real_use);
            f(name)
        } else {
            0
        }
    }
}
extern "C" fn trace_action(action: *mut u8) {
    unsafe {
        log_call(b"action", if action.is_null() { core::ptr::null() } else { rs(action, DA_NAME) });
        if T.real_action != 0 {
            let f: extern "C" fn(*mut u8) = core::mem::transmute(T.real_action);
            f(action);
        }
    }
}
unsafe fn wrap_hooks() {
    let use_p = ga(G_LS_USE_FN) as *mut usize;
    let act_p = ga(G_LS_ACTION_FN) as *mut usize;
    let mine_use = trace_use as *const () as usize;
    let mine_act = trace_action as *const () as usize;
    if *use_p != 0 && *use_p != mine_use {
        T.real_use = *use_p;
        *use_p = mine_use;
    }
    if *act_p != 0 && *act_p != mine_act {
        T.real_action = *act_p;
        *act_p = mine_act;
    }
}

unsafe fn ls_info(l: usize) -> *mut u8 {
    elem(ga(G_LS_TABLE), S_LS_INFO, l)
}

/// The frame hook: 0 none, 1 the level's own, 2 parked by a cutscene, 3 other.
unsafe fn script_hook_code() -> i32 {
    let f = gp(G_LS_FRAME_FN);
    if f.is_null() {
        return 0;
    }
    let cur = gi(G_CUR_LEVEL_INDEX);
    if cur >= 0 && (cur as i64) < v(K_NUM_LEVEL_SCRIPTS) && f == rp(ls_info(cur as usize), LS_FRAME) {
        return 1;
    }
    if f as *mut c_void == harness_script_cutscene_done() {
        2
    } else {
        3
    }
}

unsafe fn cutscene_entry_index(e: *const u8) -> i32 {
    let base = ga(G_CS_ENTRIES) as *const u8;
    let size = v(S_CS_ENTRY) as usize;
    let end = base.add(v(K_MAX_CUTSCENES) as usize * size);
    if !e.is_null() && e >= base && e < end {
        ((e as usize - base as usize) / size) as i32
    } else if e.is_null() {
        -1
    } else {
        -2
    }
}
unsafe fn cutscene_name_index(name: *const c_char) -> i32 {
    if name.is_null() {
        return -1;
    }
    let n = gi(G_CS_NUM_ENTRIES);
    for k in 0..min_count(n, v(K_MAX_CUTSCENES)) {
        if rs(elem(ga(G_CS_ENTRIES), S_CS_ENTRY, k), CE_NAME) == name {
            return k as i32;
        }
    }
    -2
}
unsafe fn cutscene_entry_name(k: i32) -> *const c_char {
    if k >= 0 && (k as i64) < v(K_MAX_CUTSCENES) {
        let nm = rs(elem(ga(G_CS_ENTRIES), S_CS_ENTRY, k as usize), CE_NAME);
        if !nm.is_null() {
            return nm as *const c_char;
        }
    }
    cs!("-")
}

#[inline(always)]
fn w(x: f32) -> f64 {
    x as f64
}

/// 1 when cur_character is inside a radius trigger, or this frame's step crosses a line trigger (x / z); the
/// arithmetic as the 64-bit build evaluates it (in double, rounded to float at each float variable).
pub unsafe fn trigger_status(t: *const u8) -> i32 {
    let c = gp(G_CUR_CHARACTER);
    if c.is_null() {
        return 0;
    }
    let ty = ri(t, TR_TYPE);
    if ty == 1 {
        let nav = rp(t, TR_NAV);
        if nav.is_null() {
            return 0;
        }
        let np = fptr(nav, NAV_POS);
        let cp = fptr(c, CH_POS);
        let dx = (w(*np) - w(*cp)) as f32;
        let dy = (w(*np.add(1)) - w(*cp.add(1))) as f32;
        let dz = (w(*np.add(2)) - w(*cp.add(2))) as f32;
        let r = rf(t, TR_RADIUS);
        return (w(dx) * w(dx) + w(dy) * w(dy) + w(dz) * w(dz) <= w(r) * w(r)) as i32;
    }
    if ty == 0 {
        let path = rp(t, TR_PATH);
        if path.is_null() {
            return 0;
        }
        let pts = rp(path, NP_POINTS) as *const f32;
        if pts.is_null() || ri(path, NP_COUNT) < 2 {
            return 0;
        }
        let lp = fptr(c, CH_LAST_POS);
        let cp = fptr(c, CH_POS);
        let mut px = *lp;
        let mut pz = *lp.add(2);
        let mut qx = *cp;
        let mut qz = *cp.add(2);
        let dx = (w(qx) - w(px)) as f32;
        let dz = (w(qz) - w(pz)) as f32;
        let len = (w(dx) * w(dx) + w(dz) * w(dz)) as f32;
        if len <= 0.0 {
            return 0;
        }
        let s = (w(0.3f32) / w(sqrtf(len))) as f32;
        px = (w(px) - w(dx) * w(s)) as f32;
        pz = (w(pz) - w(dz) * w(s)) as f32;
        qx = (w(qx) + w(dx) * w(s)) as f32;
        qz = (w(qz) + w(dz) * w(s)) as f32;
        let (ax, az) = (*pts, *pts.add(2));
        let (bx, bz) = (*pts.add(3), *pts.add(5));
        let d1 = ((w(bx) - w(ax)) * (w(pz) - w(az)) - (w(bz) - w(az)) * (w(px) - w(ax))) as f32;
        let d2 = ((w(bx) - w(ax)) * (w(qz) - w(az)) - (w(bz) - w(az)) * (w(qx) - w(ax))) as f32;
        let d3 = ((w(qx) - w(px)) * (w(az) - w(pz)) - (w(qz) - w(pz)) * (w(ax) - w(px))) as f32;
        let d4 = ((w(qx) - w(px)) * (w(bz) - w(pz)) - (w(qz) - w(pz)) * (w(bx) - w(px))) as f32;
        return (((d1 < 0.0) != (d2 < 0.0)) && ((d3 < 0.0) != (d4 < 0.0))) as i32;
    }
    0
}

unsafe fn hash_str(s: *const c_char) -> u32 {
    let mut h = Fnv::new();
    if !s.is_null() {
        h.s(s);
    }
    h.h as u32
}

unsafe fn so_action(so: *const u8, a: usize) -> *mut u8 {
    elem(at(so, SO_ACTIONS), S_SO_ACTION, a)
}

unsafe fn hash_script_object_actions(h: &mut Fnv, so: *const u8) {
    let n = ri(so, SO_NUM_ACTIONS);
    h.i(n);
    let mut a = 0;
    while a < n && a < 54 {
        let p = so_action(so, a as usize);
        h.i(ri(p, SA_TYPE));
        h.i(ri(p, SA_ARG0C));
        h.i(ri(p, SA_ARG10));
        h.u(ru(p, SA_FLAG14));
        a += 1;
    }
    h.i(!rp(so, SO_PATH).is_null() as i32);
    h.s(rs(so, SO_TRIGGER));
}

unsafe fn hash_scripts_w(h: &mut Fnv) {
    for var in script_vars() {
        sv_hash(h, var);
    }
}

unsafe fn hash_scripts_q(q: &mut Fnv) {
    let cs_ = ga(G_CUTSCENE);
    q.i(cutscene_entry_index(rp(cs_, CS_DATA)));
    q.i(ri(cs_, CS_NUM_SEQUENCES));
    q.i(ri(cs_, CS_CUR_SEQUENCE));
    q.i(ri(cs_, CS_CUR_FADE_EVENT));
    q.u(ru(cs_, CS_SEQUENCE_STARTED));
    q.f(rf(cs_, CS_TIME_OFFSET));
    q.f(rf(cs_, CS_END_TIME));
    q.i(ri(cs_, CS_VIS_INDEX));
    q.f(gf(G_CS_LAST_TIME));
    let fx = at(cs_, CS_FX_HANDLES);
    for k in 0..v(K_MAX_CS_SHOT_EFFECTS) as usize {
        q.i(load(fx.add(k * d_size(CS_FX_HANDLES)), CS_FX_HANDLES) as i32);
    }
    q.i(cutscene_name_index(gs(G_CS_PENDING_NAME)));
    let na = gi(G_CS_NUM_SAVED_ACTORS);
    q.i(na);
    for k in 0..min_count(na, v(K_MAX_CS_SAVED_ACTORS)) {
        let a = elem(ga(G_CS_SAVED_ACTORS), S_CS_SAVED_ACTOR, k);
        q.i(ri(a, CSA_NAME_HASH));
        for b in 2..6 {
            q.u(harness_bits(b, a) as u32);
        }
    }
    q.s(gs(G_CS_SCRIPT_NAME));
    q.f(gf(G_CS_TIME));
    let nso = gi(G_CS_SO_COUNT);
    q.i(nso);
    q.i(gi(G_CS_NAV_COUNT));
    for k in 0..min_count(nso, v(K_MAX_CS_SCRIPT_OBJECTS)) {
        let so = cs_script_object(k);
        let em = ri(so, SO_END_MODE);
        q.i(em);
        if em == -1 {
            continue;
        }
        q.i(ri(so, SO_CUR_ACTION));
        q.i(ri(so, SO_HANDLE));
        q.u(ru(so, SO_SUSPENDED));
        q.u(ru(so, SO_HIDDEN));
        q.i(trem(ri(so, SO_TIMER)));
        hash_script_object_actions(q, so);
    }
    q.i(script_hook_code());
    q.i(!gp(G_CS_DONE_CALLBACK).is_null() as i32);
    q.i(!gp(G_CS_SAVED_FRAME_FN).is_null() as i32);
    q.u(gu(G_GAME_FLAGS) & v(K_GF_CUTSCENE) as u32);
}

unsafe fn exit_index() -> i32 {
    let xt = gs(G_EXIT_TRIGGER) as *mut u8;
    let mut xi = -1;
    for t in 0..min_count(gi(G_TRIGGER_COUNT), v(K_MAX_TRIGGERS)) {
        if xt == (rs(trigger(t), TR_NAME) as *mut u8) {
            xi = t as i32;
        }
    }
    xi
}

unsafe fn hash_scripts_e(e: &mut Fnv) {
    let tc = gi(G_TRIGGER_COUNT);
    for t in 0..min_count(tc, v(K_MAX_TRIGGERS)) {
        e.u(ru(trigger(t), TR_FLAGS));
        e.i(trigger_status(trigger(t)));
    }
    let xi = exit_index();
    e.i(if (gs(G_EXIT_TRIGGER) as *mut u8).is_null() { -1 } else { xi });
    e.i(gi(G_EXIT_TRIGGER_INDEX));
    e.u(hash_str(gs(G_PENDING_EXIT_NAME)));
    e.fs(ga(G_EXIT_RETURN_POS) as *const f32, 3);
    e.u(gu(G_EXIT_BLOCK_FLAGS));
    e.u(gu(G_GAME_FROZEN));
    e.u(gu(G_LS_RESTARTING));
    e.u(gu(G_NO_CUTSCENES));
    e.u(gu(G_DO_FRAME_CALLBACK));
    e.i(gi(G_LEVEL_MUSIC));
    e.i(trem(ld_i(ga(G_MUSIC_STOP_TIMER).add(off(GT_VALUE)))));
    let lc = gi(G_LC_COUNT);
    e.i(lc);
    for k in 0..min_count(lc, 50) {
        e.u(ru(elem(ga(G_LC_ENTRIES), S_LC_ENTRY, k), LC_FLAGS));
    }
    for k in 0..v(K_MAX_AVOID_SPLINES) as usize {
        let a = elem(ga(G_AVOID_SPLINES), S_AVOID_SPLINE, k);
        e.i(ri(a, AS_KEY));
        e.i(ri(a, AS_SPLINE));
    }
    let cv = ga(G_CONVERSATION_ACTIVE);
    e.i(ri(cv, CV_STATE));
    let sp = rp(cv, CV_SPEAKER);
    e.i(if sp.is_null() { -1 } else { ri(sp, CH_HANDLE) });
    for k in 0..min_count(so_count(), v(K_MAX_SCRIPT_OBJECTS)) {
        let so = script_object(k);
        if ri(so, SO_END_MODE) != -1 {
            hash_script_object_actions(e, so);
        }
    }
    let n = call_n();
    e.i(n);
    for k in 0..min_count(n, SCRIPT_CALL_LOG as i64) {
        e.s(call_entry(k));
    }
}

unsafe fn ev_level_data(d: &mut DLine, l: usize) {
    let t = &mut T;
    let ld = sg_level(l);
    let data = rp(ld, LD_DATA);
    let size = if !data.is_null() && ri(ld, LD_SIZE) > 0 { ri(ld, LD_SIZE) } else { 0 };
    if size != t.snap_lvl_size[l] {
        if t.snap_valid && (size != 0 || t.snap_lvl_size[l] != 0) {
            dput!(d, " lvlsize:%d:%d>%d", l as c_int, t.snap_lvl_size[l], size);
        }
        free(t.snap_lvl[l] as *mut c_void);
        t.snap_lvl[l] = if size != 0 { malloc(size as usize) as *mut u8 } else { core::ptr::null_mut() };
        t.snap_lvl_size[l] = size;
        if !t.snap_lvl[l].is_null() {
            core::ptr::copy_nonoverlapping(data, t.snap_lvl[l], size as usize);
        }
        return;
    }
    if size == 0 || memcmp(t.snap_lvl[l] as *const c_void, data as *const c_void, size as usize) == 0 {
        return;
    }
    let sn = t.snap_lvl[l];
    if t.snap_valid {
        let nf = ru(ld, LD_NUM_FLAGS);
        let nb = ru(ld, LD_NUM_BITS);
        let ni = ri(ld, LD_NUM_INTS);
        let nfl = ri(ld, LD_NUM_FLOATS);
        let mut k = 0u32;
        while k < nf && (k >> 3) < size as u32 {
            let o = (*sn.add((k >> 3) as usize) >> (k & 7)) & 1;
            let n = (*data.add((k >> 3) as usize) >> (k & 7)) & 1;
            if o != n {
                dput!(d, " flag:%d.%u:%d>%d", l as c_int, k, o as c_int, n as c_int);
            }
            k += 1;
        }
        let vars = (nf.wrapping_add(nb).wrapping_add(7) / 8) as usize;
        let mut k = 0;
        while k < ni && vars + 4 * (k as usize + 1) <= size as usize {
            let o = ld_i(sn.add(vars + 4 * k as usize));
            let n = ld_i(data.add(vars + 4 * k as usize));
            if o != n {
                dput!(d, " int:%d.%d:%d>%d", l as c_int, k, o, n);
            }
            k += 1;
        }
        let fo = vars.wrapping_add(4 * ni as isize as usize);
        let mut k = 0;
        while k < nfl && fo + 4 * (k as usize + 1) <= size as usize {
            let o = ld_i(sn.add(fo + 4 * k as usize));
            let n = ld_i(data.add(fo + 4 * k as usize));
            if o != n {
                dput!(d, " float:%d.%d:%.9g>%.9g", l as c_int, k, f32::from_bits(o as u32) as f64,
                      f32::from_bits(n as u32) as f64);
            }
            k += 1;
        }
        let mut changed = 0u32;
        let mut k = nf;
        while k < nf.wrapping_add(nb) && (k >> 3) < size as u32 {
            changed += (((*sn.add((k >> 3) as usize) ^ *data.add((k >> 3) as usize)) >> (k & 7)) & 1) as u32;
            k += 1;
        }
        if changed != 0 {
            dput!(d, " automap:%d:%u", l as c_int, changed);
        }
    }
    core::ptr::copy_nonoverlapping(data, sn, size as usize);
}

unsafe fn fmt_so_change(d: &mut DLine, cs_kind: bool, k: usize, old: i32, a: i32) {
    if old == -2 {
        if cs_kind {
            dput!(d, " cso:%d:->%d", k as c_int, a);
        } else {
            dput!(d, " so:%d:->%d", k as c_int, a);
        }
    } else if a == -2 {
        if cs_kind {
            dput!(d, " cso:%d:%d>-", k as c_int, old);
        } else {
            dput!(d, " so:%d:%d>-", k as c_int, old);
        }
    } else if cs_kind {
        dput!(d, " cso:%d:%d>%d", k as c_int, old, a);
    } else {
        dput!(d, " so:%d:%d>%d", k as c_int, old, a);
    }
}

unsafe fn put_name_hashes(n: &mut DLine, label: *const c_char, cnt: i32, hashes: *const u8) {
    dput!(n, "%s", label);
    let mut k = 0;
    while k < cnt && !hashes.is_null() {
        let x = *(hashes as *const u32).add(k as usize);
        if k != 0 {
            dput!(n, ",%x", x);
        } else {
            dput!(n, " %x", x);
        }
        k += 1;
    }
    if cnt == 0 || hashes.is_null() {
        dput!(n, " -");
    }
}

unsafe fn script_events(f: *mut File, frame: i32) {
    let t = &mut T;
    let mut dl = DLine::new();
    let d = &mut dl;
    dput!(d, "T %d", frame);
    let start = d.n;
    let cn = call_n();
    for k in 0..min_count(cn, SCRIPT_CALL_LOG as i64) {
        dput!(d, " %s", call_entry(k));
    }
    if cn > SCRIPT_CALL_LOG as i32 {
        dput!(d, " calls:%d", cn);
    }
    let cur = gi(G_CUR_LEVEL_INDEX);
    if t.snap_valid && cur != t.snap_level {
        dput!(d, " level:%d>%d", t.snap_level, cur);
    }
    // the unit globals
    let mut off_ = 0usize;
    for var in script_vars() {
        let mut b = [0u8; 512];
        let n = sv_canon(var, &mut b);
        if t.snap_valid && t.snap_vars[off_..off_ + n] != b[..n] {
            dput!(d, " var:%s:", var.name);
            sv_format(d, var, t.snap_vars.as_ptr().add(off_));
            dput!(d, ">");
            sv_format(d, var, b.as_ptr());
        }
        t.snap_vars[off_..off_ + n].copy_from_slice(&b[..n]);
        off_ += n;
    }
    // the triggers
    let tc = gi(G_TRIGGER_COUNT);
    let tripped = v(K_TRIGGER_TRIPPED) as u32;
    let same_table = t.snap_valid && cur == t.snap_level && tc == t.snap_trig_count;
    for k in 0..min_count(tc, v(K_MAX_TRIGGERS)) {
        let tr = trigger(k);
        let fl = ru(tr, TR_FLAGS);
        let st = trigger_status(tr);
        if same_table {
            if (fl & tripped) != 0 && (t.snap_trig_flags[k] & tripped) == 0 {
                dput!(d, " trip:%d", k as c_int);
            }
            if (fl & !tripped) != (t.snap_trig_flags[k] & !tripped) {
                dput!(d, " tflags:%d:%x>%x", k as c_int, t.snap_trig_flags[k], fl);
            }
            let ty = ri(tr, TR_TYPE);
            if ty == 1 && st != t.snap_trig_status[k] {
                if st != 0 {
                    dput!(d, " in:%d", k as c_int);
                } else {
                    dput!(d, " out:%d", k as c_int);
                }
            }
            if ty == 0 && st != 0 {
                dput!(d, " cross:%d", k as c_int);
            }
        }
        t.snap_trig_flags[k] = fl;
        t.snap_trig_status[k] = st;
    }
    t.snap_trig_count = tc;
    let xt = gs(G_EXIT_TRIGGER) as *mut u8;
    if t.snap_valid && xt as usize != t.snap_exit && !xt.is_null() {
        let xi = exit_index();
        let mut nm = [0u8; 32];
        dump_name(&mut nm, xt as *const c_char);
        dput!(d, " exit:%d:%s", xi, nm.as_ptr());
    }
    t.snap_exit = xt as usize;
    // the cutscene
    let cs_ = ga(G_CUTSCENE);
    let csi = cutscene_entry_index(rp(cs_, CS_DATA));
    let pend = cutscene_name_index(gs(G_CS_PENDING_NAME));
    let hook = script_hook_code();
    let conv = ri(ga(G_CONVERSATION_ACTIVE), CV_STATE);
    let shot = ri(cs_, CS_CUR_SEQUENCE);
    let csn = gs(G_CS_SCRIPT_NAME);
    if t.snap_valid {
        let mut nm = [0u8; 32];
        if csi != t.snap_cs {
            dump_name(&mut nm, if csi >= 0 { cutscene_entry_name(csi) } else { cs!("-") });
            dput!(d, " cs:%s", nm.as_ptr());
        }
        if shot != t.snap_shot && csi >= 0 {
            dput!(d, " shot:%d", shot);
        }
        if pend != t.snap_pending {
            dump_name(&mut nm, if pend >= 0 { cutscene_entry_name(pend) } else { cs!("-") });
            dput!(d, " pending:%s", nm.as_ptr());
        }
        if strcmp(t.snap_cscript.as_ptr() as *const c_char, csn) != 0 {
            dump_name(&mut nm, if *csn != 0 { csn } else { cs!("-") });
            dput!(d, " cscript:%s", nm.as_ptr());
        }
        if hook != t.snap_hook {
            dput!(d, " hook:%d>%d", t.snap_hook, hook);
        }
        if conv != t.snap_conv {
            dput!(d, " conv:%d>%d", t.snap_conv, conv);
        }
    }
    t.snap_cs = csi;
    t.snap_shot = shot;
    t.snap_pending = pend;
    t.snap_hook = hook;
    t.snap_conv = conv;
    core::ptr::copy_nonoverlapping(csn as *const u8, t.snap_cscript.as_mut_ptr(), 0x24);
    // the script objects' actions
    let same_level = t.snap_valid && cur == t.snap_level;
    let nso = so_count();
    for k in 0..v(K_MAX_SCRIPT_OBJECTS) as usize {
        let a = if (k as i32) < nso && ri(script_object(k), SO_END_MODE) != -1 {
            ri(script_object(k), SO_CUR_ACTION)
        } else {
            -2
        };
        if !same_level {
            t.snap_so[k] = -2;
        }
        if a == -1 {
            continue;
        }
        if same_level && a != t.snap_so[k] {
            fmt_so_change(d, false, k, t.snap_so[k], a);
        }
        t.snap_so[k] = a;
    }
    let ncso = gi(G_CS_SO_COUNT);
    for k in 0..v(K_MAX_CS_SCRIPT_OBJECTS) as usize {
        let a = if (k as i32) < ncso && ri(cs_script_object(k), SO_END_MODE) != -1 {
            ri(cs_script_object(k), SO_CUR_ACTION)
        } else {
            -2
        };
        if !t.snap_valid {
            t.snap_cso[k] = -2;
        }
        if a == -1 {
            continue;
        }
        if t.snap_valid && a != t.snap_cso[k] {
            fmt_so_change(d, true, k, t.snap_cso[k], a);
        }
        t.snap_cso[k] = a;
    }
    // the save's script variables, every level
    for l in 0..v(K_SG_NUM_LEVELS) as usize {
        ev_level_data(d, l);
    }
    let t = &mut T;
    t.snap_level = cur;
    if d.n > start {
        d.write(f);
    }
    if !t.snap_valid {
        for l in 0..v(K_NUM_LEVEL_SCRIPTS) as usize {
            let li = ls_info(l);
            let (nf, ni, nfl) = (ri(li, LS_NUM_FLAGS), ri(li, LS_NUM_INTS), ri(li, LS_NUM_FLOATS));
            if nf == 0 && ni == 0 && nfl == 0 {
                continue;
            }
            let mut nl = DLine::new();
            let n = &mut nl;
            dput!(n, "N %d", l as c_int);
            put_name_hashes(n, cs!(" f"), nf, rp(li, LS_FLAG_HASHES));
            put_name_hashes(n, cs!(" i"), ni, rp(li, LS_INT_HASHES));
            put_name_hashes(n, cs!(" d"), nfl, rp(li, LS_FLOAT_HASHES));
            n.write(f);
        }
    }
    t.snap_valid = true;
}

unsafe fn dump_script_object_actions(d: &mut DLine, so: *const u8) {
    dput!(d, " acts=");
    let n = ri(so, SO_NUM_ACTIONS);
    let mut a = 0;
    while a < n && a < 54 {
        let p = so_action(so, a as usize);
        if a != 0 {
            dput!(d, ",%d:%d:%d:%d", ri(p, SA_TYPE), ri(p, SA_ARG0C), ri(p, SA_ARG10), ru(p, SA_FLAG14));
        } else {
            dput!(d, "%d:%d:%d:%d", ri(p, SA_TYPE), ri(p, SA_ARG0C), ri(p, SA_ARG10), ru(p, SA_FLAG14));
        }
        a += 1;
    }
    if n == 0 {
        dput!(d, "-");
    }
    let mut nm = [0u8; 40];
    let tr = rs(so, SO_TRIGGER);
    dump_name(&mut nm, if *tr != 0 { tr } else { core::ptr::null() });
    dput!(d, " path=%d trigger=%s", !rp(so, SO_PATH).is_null() as c_int, nm.as_ptr());
}

unsafe fn dump_scripts(f: *mut File, frame: i32) {
    // W: one line per unit
    let vars = script_vars();
    let mut k = 0;
    while k < vars.len() {
        let mut dl = DLine::new();
        let d = &mut dl;
        let unit = vars[k].unit;
        dput!(d, "D %d W %s", frame, unit);
        while k < vars.len() && vars[k].unit == unit {
            let mut b = [0u8; 512];
            sv_canon(&vars[k], &mut b);
            dput!(d, " %s=", vars[k].name);
            sv_format(d, &vars[k], b.as_ptr());
            k += 1;
        }
        d.write(f);
    }
    // Q: the cutscene
    {
        let cs_ = ga(G_CUTSCENE);
        let mut dl = DLine::new();
        let d = &mut dl;
        let ci = cutscene_entry_index(rp(cs_, CS_DATA));
        let pi = cutscene_name_index(gs(G_CS_PENDING_NAME));
        let (mut nm, mut pn, mut sn) = ([0u8; 32], [0u8; 32], [0u8; 40]);
        dump_name(&mut nm, if ci >= 0 { cutscene_entry_name(ci) } else { cs!("-") });
        dump_name(&mut pn, if pi >= 0 { cutscene_entry_name(pi) } else { cs!("-") });
        let csn = gs(G_CS_SCRIPT_NAME);
        dump_name(&mut sn, if *csn != 0 { csn } else { cs!("-") });
        dput!(d, "D %d Q entry=%d name=%s shots=%d shot=%d fade=%d started=%d offset=%.9g end=%.9g vis=%d last=%.9g",
              frame, ci, nm.as_ptr(), ri(cs_, CS_NUM_SEQUENCES), ri(cs_, CS_CUR_SEQUENCE), ri(cs_, CS_CUR_FADE_EVENT),
              ri(cs_, CS_SEQUENCE_STARTED), rf(cs_, CS_TIME_OFFSET) as f64, rf(cs_, CS_END_TIME) as f64,
              ri(cs_, CS_VIS_INDEX), gf(G_CS_LAST_TIME) as f64);
        dput!(d, " fx=");
        let fx = at(cs_, CS_FX_HANDLES);
        for k in 0..v(K_MAX_CS_SHOT_EFFECTS) as usize {
            let x = load(fx.add(k * d_size(CS_FX_HANDLES)), CS_FX_HANDLES) as i32;
            if k != 0 {
                dput!(d, ",%d", x);
            } else {
                dput!(d, "%d", x);
            }
        }
        dput!(d, " pending=%d pendname=%s actors=%d", pi, pn.as_ptr(), gi(G_CS_NUM_SAVED_ACTORS));
        dput!(d, " cscript=%s ctime=%.9g cobjs=%d cnavs=%d hook=%d done=%d saved=%d gfcutscene=%d", sn.as_ptr(),
              gf(G_CS_TIME) as f64, gi(G_CS_SO_COUNT), gi(G_CS_NAV_COUNT), script_hook_code(),
              !gp(G_CS_DONE_CALLBACK).is_null() as c_int, !gp(G_CS_SAVED_FRAME_FN).is_null() as c_int,
              ((gu(G_GAME_FLAGS) & v(K_GF_CUTSCENE) as u32) != 0) as c_int);
        d.write(f);
    }
    // E: triggers, exits, hooks, containers, conversation
    {
        let mut dl = DLine::new();
        let d = &mut dl;
        dput!(d, "D %d E", frame);
        let tc = gi(G_TRIGGER_COUNT);
        for t in 0..min_count(tc, v(K_MAX_TRIGGERS)) {
            dput!(d, " trig%d=%x/%d", t as c_int, ru(trigger(t), TR_FLAGS), trigger_status(trigger(t)));
        }
        let xi = exit_index();
        dput!(d, " exit=%d exitindex=%d pendexit=%08x returnpos=", if (gs(G_EXIT_TRIGGER) as *mut u8).is_null() { -1 } else { xi },
              gi(G_EXIT_TRIGGER_INDEX), hash_str(gs(G_PENDING_EXIT_NAME)));
        d.fl(ga(G_EXIT_RETURN_POS) as *const f32, 3);
        dput!(d, " block=%u frozen=%d restarting=%d nocutscenes=%d framecb=%d music=%d musictimer=",
              gu(G_EXIT_BLOCK_FLAGS), gu(G_GAME_FROZEN), gu(G_LS_RESTARTING), gu(G_NO_CUTSCENES),
              gu(G_DO_FRAME_CALLBACK), gi(G_LEVEL_MUSIC));
        d.ti(trem(ld_i(ga(G_MUSIC_STOP_TIMER).add(off(GT_VALUE)))), false);
        dput!(d, " lc=");
        let lc = gi(G_LC_COUNT);
        for k in 0..min_count(lc, 50) {
            dput!(d, "%d", (ru(elem(ga(G_LC_ENTRIES), S_LC_ENTRY, k), LC_FLAGS) & 1) as c_int);
        }
        if lc == 0 {
            dput!(d, "-");
        }
        dput!(d, " avoid=");
        for k in 0..v(K_MAX_AVOID_SPLINES) as usize {
            let a = elem(ga(G_AVOID_SPLINES), S_AVOID_SPLINE, k);
            if k != 0 {
                dput!(d, ",%d:%d", ri(a, AS_KEY), ri(a, AS_SPLINE));
            } else {
                dput!(d, "%d:%d", ri(a, AS_KEY), ri(a, AS_SPLINE));
            }
        }
        let cv = ga(G_CONVERSATION_ACTIVE);
        let sp = rp(cv, CV_SPEAKER);
        dput!(d, " conv=%d speaker=%d calls=%d", ri(cv, CV_STATE), if sp.is_null() { -1 } else { ri(sp, CH_HANDLE) },
              call_n());
        d.write(f);
    }
    // Y: each level's script variables in the save
    for l in 0..v(K_SG_NUM_LEVELS) as usize {
        let ld = sg_level(l);
        let data = rp(ld, LD_DATA);
        let size = ri(ld, LD_SIZE);
        if data.is_null() || size <= 0 {
            continue;
        }
        let mut dl = DLine::new();
        let d = &mut dl;
        dput!(d, "D %d Y %d flags=", frame, l as c_int);
        let nf = ru(ld, LD_NUM_FLAGS);
        let nb = ru(ld, LD_NUM_BITS);
        let ni = ri(ld, LD_NUM_INTS);
        let nfl = ri(ld, LD_NUM_FLOATS);
        let mut nset = 0;
        let mut k = 0u32;
        while k < nf && ((k >> 3) as i32) < size {
            if (*data.add((k >> 3) as usize) >> (k & 7)) & 1 != 0 {
                if nset != 0 {
                    dput!(d, ",%u", k);
                } else {
                    dput!(d, "%u", k);
                }
                nset += 1;
            }
            k += 1;
        }
        if nset == 0 {
            dput!(d, "-");
        }
        let vars = (nf.wrapping_add(nb).wrapping_add(7) / 8) as usize;
        dput!(d, " ints=");
        let mut k = 0;
        while k < ni && vars + 4 * (k as usize + 1) <= size as usize {
            let x = ld_i(data.add(vars + 4 * k as usize));
            if k != 0 {
                dput!(d, ",%d", x);
            } else {
                dput!(d, "%d", x);
            }
            k += 1;
        }
        if ni == 0 {
            dput!(d, "-");
        }
        let fo = vars.wrapping_add(4 * ni as isize as usize);
        dput!(d, " floats=");
        let mut k = 0;
        while k < nfl && fo + 4 * (k as usize + 1) <= size as usize {
            let x = (data.add(fo + 4 * k as usize) as *const f32).read_unaligned() as f64;
            if k != 0 {
                dput!(d, ",%.9g", x);
            } else {
                dput!(d, "%.9g", x);
            }
            k += 1;
        }
        if nfl == 0 {
            dput!(d, "-");
        }
        d.write(f);
    }
    // J / Z: the action lists
    for k in 0..min_count(so_count(), v(K_MAX_SCRIPT_OBJECTS)) {
        let so = script_object(k);
        if ri(so, SO_END_MODE) == -1 {
            continue;
        }
        let mut dl = DLine::new();
        let d = &mut dl;
        dput!(d, "D %d J %d", frame, k as c_int);
        dump_script_object_actions(d, so);
        d.write(f);
    }
    for k in 0..min_count(gi(G_CS_SO_COUNT), v(K_MAX_CS_SCRIPT_OBJECTS)) {
        let so = cs_script_object(k);
        if ri(so, SO_END_MODE) == -1 {
            continue;
        }
        let mut dl = DLine::new();
        let d = &mut dl;
        dput!(d, "D %d Z %d handle=%d endmode=%d action=%d,%d susp=%d hidden=%d timer=", frame, k as c_int,
              ri(so, SO_HANDLE), ri(so, SO_END_MODE), ri(so, SO_CUR_ACTION), ri(so, SO_NUM_ACTIONS),
              ri(so, SO_SUSPENDED), ri(so, SO_HIDDEN));
        d.ti(trem(ri(so, SO_TIMER)), false);
        dump_script_object_actions(d, so);
        d.write(f);
    }
}

unsafe fn scripts_epoch() {
    T.snap_valid = false;
    if !T.dual {
        T.call_n = 0;
    }
}

// ---- the frame ----
unsafe fn trace_frame(frame: i32) {
    let t = &mut T;
    if t.file.is_null() || gi(G_EXP_EPOCHS) == 0 || (t.last > 0 && frame > t.last) {
        return;
    }
    let (mut t0, mut t1) = (0i64, 0i64);
    QueryPerformanceCounter(&mut t0);
    trace_frame_body(frame);
    QueryPerformanceCounter(&mut t1);
    let t = &mut T;
    let dd = t1 - t0;
    t.ticks += dd;
    t.ticks_n += 1;
    if dd > t.ticks_max {
        t.ticks_max = dd;
    }
    if frame % 600 == 0 || frame == t.last {
        if t.qpf == 0 {
            QueryPerformanceFrequency(&mut t.qpf);
        }
        let us = 1e6 / t.qpf as f64;
        fpr!(t.file, "# cost frame %d: %d frames traced, mean %.1f us, max %.1f us\n", frame, t.ticks_n,
             if t.ticks_n != 0 { t.ticks as f64 * us / t.ticks_n as f64 } else { 0.0 }, t.ticks_max as f64 * us);
    }
}

unsafe fn trace_frame_body(frame: i32) {
    super::count(super::C_TRACE_FRAMES);
    let f = T.file;
    let (mut all, mut cam, mut party, mut living, mut objs) = (Fnv::new(), Fnv::new(), Fnv::new(), Fnv::new(), Fnv::new());
    let (mut ai, mut cmb, mut fx, mut inv, mut story, mut lvl) =
        (Fnv::new(), Fnv::new(), Fnv::new(), Fnv::new(), Fnv::new(), Fnv::new());
    let mut nl = 0;
    let mut no = 0;
    let (mut o, s) = living_first();
    while !o.is_null() && o != s {
        hash_character(&mut living, o);
        if ri(o, CH_TYPE) == 7 {
            hash_character(&mut party, o);
        }
        hash_ai(&mut ai, o);
        hash_combat(&mut cmb, o);
        hash_status(&mut fx, o);
        nl += 1;
        o = rp(o, CH_LIVE_NEXT);
    }
    hash_spells(&mut fx);
    hash_inventory(&mut inv);
    hash_story(&mut story);
    hash_level(&mut lvl);
    hash_camera_ext(&mut cam);
    let (mut o, s) = obj_first();
    while !o.is_null() && o != s {
        if harness_is_living(o) == 0 {
            objs.i(ri(o, OB_HANDLE));
            objs.i(ri(o, OB_TYPE));
            objs.fs(fptr(o, OB_POS), 3);
            objs.fs(fptr(o, OB_ORIENT), 9);
            objs.u(ru(o, OB_OBJ_FLAGS));
            no += 1;
        }
        o = rp(o, OB_NEXT);
    }
    let camp = ga(G_CAMERA);
    let ep = fptr(camp, CA_EYE_POS);
    let eo = fptr(camp, CA_EYE_ORIENT);
    cam.fs(ep, 3);
    cam.fs(eo, 9);
    cam.f(gf(G_LEVEL_TIME));
    let t1 = gi(G_TICKER).wrapping_sub(gi(G_EXP_TICKER_BASE));
    let t2 = gi(G_REALTIME_TICKER).wrapping_sub(gi(G_EXP_REALTIME_BASE));
    let t3 = gi(G_UNPAUSED).wrapping_sub(gi(G_EXP_UNPAUSED_BASE));
    let (mut rs_, mut rc) = (0u32, 0u32);
    harness_get_rand(&mut rs_, &mut rc);
    let (state, screen, flags) = (gi(G_STATE), gi(G_SCREEN), gi(G_GAME_FLAGS));
    all.i(frame);
    all.u(rs_);
    all.u(rc);
    all.i(t1);
    all.i(t2);
    all.i(t3);
    all.i(state);
    all.i(screen);
    all.i(flags);
    for h in [cam.h, living.h, objs.h, ai.h, cmb.h, fx.h, inv.h, story.h, lvl.h] {
        let b = h.to_le_bytes();
        all.bytes(b.as_ptr(), 8);
    }
    fpr!(f, "F %d r %08x %u t %d %d %d s %d %d %x h %016llx c %016llx p %016llx l %016llx %d o %016llx %d a %016llx k %016llx x %016llx i %016llx g %016llx v %016llx",
         frame, rs_, rc, t1, t2, t3, state, screen, flags, all.h, cam.h, party.h, living.h, nl as c_int, objs.h,
         no as c_int, ai.h, cmb.h, fx.h, inv.h, story.h, lvl.h);
    let t = &mut T;
    if t.scripts {
        let (mut sw, mut sq, mut se) = (Fnv::new(), Fnv::new(), Fnv::new());
        hash_scripts_w(&mut sw);
        hash_scripts_q(&mut sq);
        hash_scripts_e(&mut se);
        fpr!(f, " w %016llx q %016llx e %016llx", sw.h, sq.h, se.h);
    }
    fputc(b'\n' as c_int, f);
    let dump = (t.every > 0 && frame % t.every == 0) || (frame >= t.from && frame <= t.to);
    if dump {
        super::count(super::C_DUMPS);
        let mut fl = [0u8; 200];
        let mut o9 = [0u8; 200];
        let mut name = [0u8; 40];
        dump_floats(&mut fl, ep, 3);
        dump_floats(&mut o9, eo, 9);
        fpr!(f, "D %d G ticker %d %d %d level_time %.9g rand %08x %u cam%s%s\n", frame, t1, t2, t3,
             gf(G_LEVEL_TIME) as f64, rs_, rc, fl.as_ptr(), o9.as_ptr());
        let (mut o, s) = living_first();
        while !o.is_null() && o != s {
            let (mut pos, mut vel, mut dest) = ([0u8; 64], [0u8; 64], [0u8; 64]);
            dump_name(&mut name, rs(o, CH_NAME));
            dump_floats(&mut pos, fptr(o, CH_POS), 3);
            dump_floats(&mut o9, fptr(o, CH_ORIENT), 9);
            dump_floats(&mut vel, fptr(o, CH_VELOCITY), 3);
            dump_floats(&mut dest, fptr(o, AI_TRAVEL_DEST), 3);
            fpr!(f, "D %d L %d %d %s pos%s orient%s hp %.9g ap %d flags %x layer %d anim %d mode %d submode %d target %d dest%s vel%s speed %.9g oflags %x\n",
                 frame, ri(o, CH_HANDLE), ri(o, CH_TYPE), name.as_ptr(), pos.as_ptr(), o9.as_ptr(),
                 rf(o, CH_HP) as f64, ri(o, CH_AP), ru(o, CH_FLAGS), ri(o, CH_LAYER), ri(o, CH_CUR_ANIM),
                 ri(o, AI_MODE), ri(o, AI_SUBMODE), ri(o, AI_TARGET), dest.as_ptr(), vel.as_ptr(),
                 rf(o, CH_FORWARD_SPEED) as f64, ru(o, CH_OBJ_FLAGS));
            o = rp(o, CH_LIVE_NEXT);
        }
        let (mut o, s) = obj_first();
        while !o.is_null() && o != s {
            if harness_is_living(o) == 0 {
                let mut pos = [0u8; 64];
                dump_floats(&mut pos, fptr(o, OB_POS), 3);
                dump_floats(&mut o9, fptr(o, OB_ORIENT), 9);
                fpr!(f, "D %d O %d %d pos%s orient%s oflags %x\n", frame, ri(o, OB_HANDLE), ri(o, OB_TYPE),
                     pos.as_ptr(), o9.as_ptr(), ru(o, OB_OBJ_FLAGS));
            }
            o = rp(o, OB_NEXT);
        }
        let (mut o, s) = living_first();
        while !o.is_null() && o != s {
            dump_ai(f, frame, o);
            o = rp(o, CH_LIVE_NEXT);
        }
        dump_world(f, frame);
        if T.scripts {
            dump_scripts(f, frame);
        }
    }
    let t = &mut T;
    if t.scripts {
        super::count(super::C_SCRIPT_FRAMES);
        script_events(f, frame);
        if !T.dual {
            T.call_n = 0;
            wrap_hooks();
        }
    }
    let t = &mut T;
    if t.rand {
        let ln = rand_log::log_count();
        let n = if ln < 256 { ln } else { 256 };
        if ln != 0 {
            fpr!(f, "R %d %d", frame, ln);
            for i in 0..n.max(0) as usize {
                let e = rand_log::log_entry(i);
                fpr!(f, " %x<%x<%x", e[0], e[1], e[2]);
            }
            fputc(b'\n' as c_int, f);
        }
    }
    if !t.dual || cfg!(feature = "repro_host") {
        rand_log::log_reset(); // (without repro_host the C++ trace resets the one log)
    }
    if frame % 60 == 0 || frame == t.last {
        fflush(f);
    }
}

// ---- the hooks ----
/// RustHarness=1: experimental/repro.cpp's tick hook.
pub extern "C" fn tick(frame: c_int) {
    unsafe {
        if T.rand {
            rand_log::log_start();
        }
        if T.on {
            trace_frame(frame);
        }
        super::agent::frame(frame);
    }
}
/// RustHarness=2: the same frame's Rust trace (before the C++ side's).
pub unsafe fn dual_tick(frame: c_int) {
    #[cfg(feature = "repro_host")]
    if T.rand {
        rand_log::log_start(); // the C++ tick has just started its own
    }
    if T.on {
        trace_frame(frame);
    }
}

pub extern "C" fn epoch() {
    unsafe {
        let t = &mut T;
        if !t.on {
            return;
        }
        if t.file.is_null() {
            t.file = fopen(t.path.as_ptr() as *const c_char, cs!("w"));
            if t.file.is_null() {
                hlog!("repro: cannot write %s", t.path.as_ptr());
                t.on = false;
                return;
            }
            setvbuf(t.file, core::ptr::null_mut(), 0 /* _IOFBF */, 1 << 20);
            fpr!(t.file, "# statetrace 1: FixedFrameTime %.6f s\n", gf(G_EXP_DT) as f64);
        }
        fpr!(t.file, "E %d\n", gi(G_EXP_EPOCHS));
        fflush(t.file);
        if t.scripts {
            scripts_epoch();
        }
    }
}

pub unsafe fn flush() {
    if !T.file.is_null() {
        fflush(T.file);
    }
}

/// modern_repro_init (dual: the Rust trace beside the C++ one, to `<trace>.rs`).
pub unsafe fn init(dual: bool) -> bool {
    if harness_host() == 0 {
        return false;
    }
    // the fixed bounds of this side's snapshot arrays
    if v(K_MAX_SCRIPT_OBJECTS) as usize > MAX_SO || v(K_MAX_TRIGGERS) as usize > MAX_TRIG
        || v(K_MAX_CS_SCRIPT_OBJECTS) as usize > MAX_CSO || v(K_SG_NUM_LEVELS) as usize > MAX_LEVELS
        || v(S_GAMETIMER) <= 0
    {
        hlog!("rust harness: an array bound of the C++ is past this side's (the trace is off)");
        return false;
    }
    let t = &mut T;
    t.dual = dual;
    t.on = harness_ini_int(cs!("Debug"), cs!("StateTrace"), 0) != 0;
    t.every = harness_ini_int(cs!("Debug"), cs!("StateTraceEvery"), 60);
    t.from = harness_ini_int(cs!("Debug"), cs!("StateTraceDumpFrom"), -1);
    t.to = harness_ini_int(cs!("Debug"), cs!("StateTraceDumpTo"), -1);
    t.last = harness_ini_int(cs!("Debug"), cs!("StateTraceLast"), 0);
    t.rand = harness_ini_int(cs!("Debug"), cs!("StateTraceRand"), 0) != 0;
    t.scripts = t.on && harness_ini_int(cs!("Debug"), cs!("StateTraceScripts"), 0) != 0;
    let mut name = [0 as c_char; MAX_PATH];
    harness_ini_str(cs!("Debug"), cs!("StateTraceFile"), cs!("agent\\statetrace.txt"), name.as_mut_ptr(),
                    MAX_PATH as c_int);
    if dual {
        harness_fmt_ms(t.path.as_mut_ptr() as *mut c_char, MAX_PATH, cs!("%s\\%s.rs"), harness_dir(), name.as_ptr());
    } else {
        harness_fmt_ms(t.path.as_mut_ptr() as *mut c_char, MAX_PATH, cs!("%s\\%s"), harness_dir(), name.as_ptr());
    }
    t.path[MAX_PATH - 1] = 0;
    if t.on {
        let mut dir = [0 as c_char; MAX_PATH];
        harness_fmt_ms(dir.as_mut_ptr(), MAX_PATH, cs!("%s\\agent"), harness_dir());
        dir[MAX_PATH - 1] = 0;
        CreateDirectoryA(dir.as_ptr(), core::ptr::null_mut());
        hlog!("repro: StateTrace to %s (dump every %d frames, and %d-%d)", t.path.as_ptr(), t.every, t.from, t.to);
        if t.scripts {
            hlog!("repro: StateTraceScripts: the level scripts' state too (w q e columns, T N lines)");
        }
    }
    if !dual {
        *(ga(G_EXP_TICK_HOOK) as *mut usize) = tick as *const () as usize;
        *(ga(G_EXP_EPOCH_HOOK) as *mut usize) = epoch as *const () as usize;
    }
    true
}
