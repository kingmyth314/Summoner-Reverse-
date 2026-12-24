//! Round 5 of the parallel Rust port (2026-12-15): vsdk/effect_mem.cpp, the engine's effect memory (the effect
//! bases of effects.arr, their stream slots in the Effects mempool, and the seven record pools of the vfx
//! instances). Notes: src/rust/notes/effect_mem.md. Glue: src/decomp/modern/rust_effect_mem.cpp.
//!
//! The data stays C++'s (the unit defines every global; these are `extern` statics under their C names, which the
//! Itanium ABI of the mingw target leaves unmangled). The 64-bit layouts: the effect records' pointer fields are
//! PTR32 (4 bytes, zero-extended: `u32` here), the free-list heads, `effect_base_names` and the Mempool's
//! destination are 8-byte pointers. The offsets are asserted on the C++ side (engine/rust/effect_mem_rust.h).
//!
//! Every index into the C++ arrays is a raw pointer offset, as the C++ reads and writes them (no bounds check:
//! the original's out-of-range reads, e.g. vfx_all_resident's name index into effect_bases, behave the same).
//! Calls out of the unit go through the glue's `rs_effect_mem_cb_*` shims; the C runtime's string functions and
//! printf are called directly. Calls inside the unit are Rust to Rust.
//!
//! PTR32 arithmetic: a PTR32 pointer plus an int (or indexed) wraps in 32 bits in the 64-bit build (clang adds with
//! `addl`), a difference of two is 64-bit over the zero-extended values: the Rust does the same.
//!
//! Float semantics: one expression, vfx_emitter_desc::get_length_seconds (vfx.h, inlined into
//! vfx_instance_create), evaluated in f64 as `-ffp-eval-method=double` compiles it: `(rate + 1) * frames` times
//! the double 1/4800 (clang folds `1.0f / 4800.0f` in double; the original multiplies by the float constant, see
//! the notes), rounded to f32 at the return; float_max compares the two f32 arguments. *Since the merge
//! (2026-12-15, D27230) both vfx.h and this copy use the float constant widened, as the binary does.*
// Not in `cargo test` builds: its externs are the game's and the glue's (the difftest links them).
#![cfg(not(test))]
#![allow(non_upper_case_globals, clippy::missing_safety_doc)]

use core::ffi::{c_char, c_int};
use core::ptr::{addr_of_mut, null_mut};

// ---- The counters ---------------------------------------------------------------------------------------------------

pub const F_CMD_SHOW: usize = 0;
pub const F_ALLOC_STREAM_BUFFER: usize = 1;
pub const F_ALIGN_UP_64: usize = 2;
pub const F_FINISH_STREAM: usize = 3;
pub const F_PRELOAD_BY_NAME: usize = 4;
pub const F_FIND_NAME: usize = 5;
pub const F_RFX_PRELOAD: usize = 6;
pub const F_RELEASE: usize = 7;
pub const F_LOAD: usize = 8;
pub const F_ALLOC_SLOT: usize = 9;
pub const F_FIND_SLOT: usize = 10;
pub const F_PRELOAD_SLOT_PTR: usize = 11;
pub const F_STREAM_SLOT_PTR: usize = 12;
pub const F_QUEUE_STREAM: usize = 13;
pub const F_GET_BASE: usize = 14;
pub const F_GET_NUM_BASES: usize = 15;
pub const F_FIND_BASE: usize = 16;
pub const F_SET_INFO: usize = 17;
pub const F_VFX_PRELOAD: usize = 18;
pub const F_BASE_RELOCATE: usize = 19;
pub const F_ENTRY_RELOCATE: usize = 20;
pub const F_PARSE_ARR_LINE: usize = 21;
pub const F_RESET_LEVEL: usize = 22;
pub const F_INIT_POOLS: usize = 23;
pub const F_SHOW_USAGE: usize = 24;
pub const F_INSTANCE_CREATE: usize = 25;
pub const F_INSTANCE_FREE: usize = 26;
pub const F_HASH_NAME: usize = 27;
pub const F_LOAD_PRELOAD_RFX: usize = 28;
pub const F_RELEASE_LEVEL_MEMORY: usize = 29;
pub const F_RELEASE_RANGE: usize = 30;
pub const F_STUB_RET1: usize = 31;
pub const F_ALL_RESIDENT: usize = 32;
pub const F_VFX_LOAD: usize = 33;
pub const F_BASE_IS_RESIDENT: usize = 34;
pub const F_IS_CUTSCENE_BASE: usize = 35;
pub const F_RELEASE_CUTSCENE_MEMORY: usize = 36;
pub const F_COUNT: usize = 37;
/// Events (after the functions): a line of effects.arr with 33 or more names (the parser writes names[32], one
/// past the caller's array, as the original); a token longer than a name slot (40 characters, or 43 for the base
/// name): strcpy runs into the next slot or past the buffer, as the original.
pub const E_PARSE_33_NAMES: usize = 37;
pub const E_PARSE_LONG_TOKEN: usize = 38;
pub const C_COUNT: usize = 39;

rs_counters!(rs_effect_mem_counters, EffectMemCounters, C_COUNT);

// ---- The C++ data -----------------------------------------------------------------------------------------------------

/// effect_base (0x14 bytes, every build): the +8 word holds the bit fields.
#[repr(C)]
pub struct EffectBase {
    pub num_nodes: u16,
    pub version: u16,
    pub table_size: i32,
    pub bits: u32,
    pub data: u32,
    pub name: u32,
}
const _: () = assert!(core::mem::size_of::<EffectBase>() == 0x14);

/// Mempool in the 64-bit build (0x20 bytes: an 8-byte destination).
#[repr(C)]
pub struct Mempool {
    pub destination: *mut u8,
    pub size: u32,
    pub offset: u32,
    pub name: [u8; 16],
}
const _: () = assert!(core::mem::size_of::<Mempool>() == 0x20);

const B_SIZE: u32 = 0x7f_ffff;
const B_LEVEL: u32 = 1 << 23;
const B_PENDING: u32 = 1 << 24;
const B_BIG: u32 = 1 << 25;
const B_CUTSCENE: u32 = 1 << 26;
const B_STREAMED: u32 = 1 << 30;
const B_RESIDENT: u32 = 1 << 31;

const CAT_LEVEL: u32 = 0;
const CAT_PRELOAD: u32 = 1;
const CAT_CUTSCENE: u32 = 3;
const CAT_CHARACTER: u32 = 5;

const MAX_EFFECT_BASES: isize = 192;
const NUM_STREAM_SLOTS: usize = 8;
const NUM_BIG_SLOTS: usize = 6;
const STREAM_SLOT_SIZE: i32 = 0x3d0c0;
const BIG_SLOT_SIZE: i32 = 0x7a140;
const EFFECTS_PRELOAD_SIZE: u32 = 0x4c4c0;
const EFFECTS_CUTSCENE_SIZE: i32 = NUM_STREAM_SLOTS as i32 * STREAM_SLOT_SIZE + NUM_BIG_SLOTS as i32 * BIG_SLOT_SIZE;
const EFFECTS_MEM_SIZE: u64 = EFFECTS_PRELOAD_SIZE as u64 + EFFECTS_CUTSCENE_SIZE as u64;
const MAX_ARR_NAMES: u32 = 32;
const ARR_NAME_LEN: usize = 41;

extern "C" {
    static mut effect_bases: [EffectBase; 192];
    static mut effect_base_names: [*const c_char; 440];
    static mut effect_base_record_index: [u8; 440];
    static mut effect_base_slot: [u8; 440];
    static mut effect_base_stream_users: [u8; 192];
    static mut effects_stream_slots: [i32; 8];
    static mut effects_stream_slots_saved: [i32; 8];
    static mut effects_stream_slots_b: [i32; 6];
    static mut effects_stream_slots_b_saved: [i32; 6];
    static mut effects_num_bases: i32;
    static mut effects_num_names: i32;
    static mut effects_preload_count: i32;
    static mut effects_mem_buffer: [u8; 0x511240];
    static mut effects_mempool: Mempool;
    static mut level_mempool: Mempool;
    static mut summon_mempool: Mempool;
    static mut effects_stream_slot_next: i32;
    static mut effects_stream_slot_b_next: i32;
    static mut effects_level_mem_mark: i32;
    static mut effects_preload_done: bool;
    static mut vfx_last_mesh_instance: *mut u8;
    static mut vfx_instance_free_list: *mut u8;
    static mut fx_rec98_free_list: *mut u8;
    static mut fx_rec30_free_list: *mut u8;
    static mut fx_rec2c_free_list: *mut u8;
    static mut fx_rec4c_free_list: *mut u8;
    static mut fx_rec28_list: *mut u8;
    static mut fx_recb0_list: *mut u8;
    static mut fx_rec48_array: [u8; 48 * 0x48];
    static mut fx_rec98_array: [u8; 384 * 0x98];
    static mut fx_rec30_array: [u8; 32 * 0x30];
    static mut fx_rec2c_array: [u8; 64 * 0x2c];
    static mut fx_rec4c_array: [u8; 128 * 0x4c];
    static mut fx_rec28_array: [u8; 6000 * 0x28];
    static mut fx_recb0_array: [u8; 128 * 0xb0];

    // The glue's shims (modern/rust_effect_mem.cpp).
    #[cfg_attr(feature = "retired_effect_mem", link_name = "rs_game_misc_effect_stream_queue_contains")] fn rs_effect_mem_cb_queue_contains(name: *const c_char) -> c_int;
    #[cfg_attr(feature = "retired_effect_mem", link_name = "rs_game_misc_effect_stream_queue_add")] fn rs_effect_mem_cb_queue_add(name: *const c_char, pool: *mut Mempool, target: *mut u8) -> c_int;
    #[cfg_attr(feature = "retired_effect_mem", link_name = "rs_game_misc_effect_stream_update")] fn rs_effect_mem_cb_stream_update() -> c_int;
    #[cfg_attr(feature = "retired_effect_mem", link_name = "rs_game_misc_effect_stream_start")] fn rs_effect_mem_cb_stream_start() -> c_int;
    #[cfg_attr(feature = "retired_effect_mem", link_name = "rs_game_misc_effect_stream_reset")] fn rs_effect_mem_cb_stream_reset();
    #[cfg_attr(feature = "retired_effect_mem", link_name = "rs_allocators_get_current_mempool")] fn rs_effect_mem_cb_get_current_mempool() -> *mut Mempool;
    #[cfg_attr(feature = "retired_effect_mem", link_name = "rs_allocators_set_current_mempool")] fn rs_effect_mem_cb_set_current_mempool(pool: *mut Mempool);
    #[cfg_attr(feature = "retired_effect_mem", link_name = "rs_mem_time_DebugError")] fn rs_effect_mem_cb_debug_error(file: *const c_char, line: c_int, msg: *const c_char);
    #[cfg_attr(feature = "retired_effect_mem", link_name = "rs_bitmaps_set_preload_on_load")] fn rs_effect_mem_cb_bm_set_preload_on_load(on: c_int);
    #[cfg_attr(feature = "retired_effect_mem", link_name = "rs_vfx_load_bitmaps")] fn rs_effect_mem_cb_load_bitmaps(base: *mut u8, flag: c_int);
    #[cfg_attr(feature = "retired_effect_mem", link_name = "rs_vfx_relocate_node")] fn rs_effect_mem_cb_relocate_node(base: *mut u8, header_base: *mut u8, data: *mut u8);
    #[cfg_attr(feature = "retired_effect_mem", link_name = "rs_vfile_File_read_line")] fn rs_effect_mem_cb_read_line(f: *mut u8, buf: *mut c_char, size: c_int, min_ver: c_int) -> c_int;
    fn rs_effect_mem_cb_init_nodes(vi: *mut u8, base: *mut u8, a: c_int, level: bool) -> c_int;
    #[cfg_attr(feature = "retired_effect_mem", link_name = "rs_vfx_release_nodes")] fn rs_effect_mem_cb_release_nodes(vi: *mut u8);
    #[cfg_attr(feature = "retired_effect_mem", link_name = "rs_lights_free_light")] fn rs_effect_mem_cb_free_light(light: *mut u8);
    #[cfg_attr(feature = "retired_effect_mem", link_name = "rs_vfx_lines_force_clear")] fn rs_effect_mem_cb_rec4c_clear(r: *mut u8);
    fn rs_effect_mem_cb_new_chars(n: c_int) -> *mut u8;
    #[cfg_attr(feature = "retired_effect_mem", link_name = "rs_path_assets_effect_base_read")] fn rs_effect_mem_cb_base_read(index: u32, nodes: *mut c_int, table_size: *mut c_int, size: *mut c_int, version: *mut c_int);

    // The C runtime.
    fn strrchr(s: *const c_char, c: c_int) -> *mut c_char;
    fn strchr(s: *const c_char, c: c_int) -> *mut c_char;
    fn _stricmp(a: *const c_char, b: *const c_char) -> c_int;
    fn strtok(s: *mut c_char, delim: *const c_char) -> *mut c_char;
    fn strcpy(d: *mut c_char, s: *const c_char) -> *mut c_char;
    fn strlen(s: *const c_char) -> usize;
    fn tolower(c: c_int) -> c_int;
    fn strncpy(d: *mut c_char, s: *const c_char, n: usize) -> *mut c_char;
    fn strncmp(a: *const c_char, b: *const c_char, n: usize) -> c_int;
    fn _strlwr(s: *mut c_char) -> *mut c_char;
}
use crate::glue::cfmt::printf;

macro_rules! cs {
    ($s:expr) => {
        concat!($s, "\0").as_ptr() as *const c_char
    };
}

// ---- Small helpers ------------------------------------------------------------------------------------------------------

#[inline(always)]
unsafe fn base_rec(i: isize) -> *mut EffectBase {
    (addr_of_mut!(effect_bases) as *mut EffectBase).offset(i)
}
#[inline(always)]
fn cat(b: u32) -> u32 {
    (b >> 27) & 7
}
#[inline(always)]
unsafe fn users(i: isize) -> *mut u8 {
    (addr_of_mut!(effect_base_stream_users) as *mut u8).offset(i)
}
#[inline(always)]
unsafe fn rec_index(id: isize) -> *mut u8 {
    (addr_of_mut!(effect_base_record_index) as *mut u8).offset(id)
}
#[inline(always)]
unsafe fn name_slot(id: isize) -> *mut u8 {
    (addr_of_mut!(effect_base_slot) as *mut u8).offset(id)
}
#[inline(always)]
unsafe fn name_at(id: isize) -> *const c_char {
    *(addr_of_mut!(effect_base_names) as *mut *const c_char).offset(id)
}
#[inline(always)]
unsafe fn slots() -> *mut i32 {
    addr_of_mut!(effects_stream_slots) as *mut i32
}
#[inline(always)]
unsafe fn slots_b() -> *mut i32 {
    addr_of_mut!(effects_stream_slots_b) as *mut i32
}
#[inline(always)]
unsafe fn mem_buffer() -> *mut u8 {
    addr_of_mut!(effects_mem_buffer) as *mut u8
}
#[inline(always)]
unsafe fn stream_buffer() -> *mut u8 {
    mem_buffer().add(EFFECTS_PRELOAD_SIZE as usize)
}
/// A PTR32 field's value as a pointer (zero-extended).
#[inline(always)]
fn p32(v: u32) -> *mut u8 {
    v as usize as *mut u8
}
/// A pointer stored into a PTR32 field (the low 32 bits).
#[inline(always)]
fn t32(p: *const u8) -> u32 {
    p as usize as u32
}
#[inline(always)]
unsafe fn rd32(p: *mut u8, off: usize) -> u32 {
    (p.add(off) as *mut u32).read_unaligned()
}
#[inline(always)]
unsafe fn wr32(p: *mut u8, off: usize, v: u32) {
    (p.add(off) as *mut u32).write_unaligned(v)
}
#[inline(always)]
unsafe fn rd16s(p: *mut u8, off: usize) -> i32 {
    (p.add(off) as *mut i16).read_unaligned() as i32
}

/// A list head: a pointer global (the pools' heads) or a PTR32 field of a record.
trait Head {
    unsafe fn get(&self) -> *mut u8;
    unsafe fn set(&self, v: *mut u8);
}
struct G(*mut *mut u8);
impl Head for G {
    unsafe fn get(&self) -> *mut u8 {
        *self.0
    }
    unsafe fn set(&self, v: *mut u8) {
        *self.0 = v
    }
}
struct F(*mut u8);
impl Head for F {
    unsafe fn get(&self) -> *mut u8 {
        p32((self.0 as *mut u32).read_unaligned())
    }
    unsafe fn set(&self, v: *mut u8) {
        (self.0 as *mut u32).write_unaligned(t32(v))
    }
}

/// vsdk.h's plist_append (the unit's fx_list_append is the same): n / p the offsets of next / prev.
#[inline(always)]
unsafe fn pl_append<H: Head>(h: &H, e: *mut u8, n: usize, p: usize) {
    let head = h.get();
    if head.is_null() {
        wr32(e, n, t32(e));
        wr32(e, p, t32(e));
        h.set(e);
    } else {
        wr32(e, p, rd32(head, p));
        wr32(e, n, t32(head));
        wr32(p32(rd32(head, p)), n, t32(e));
        wr32(head, p, t32(e));
    }
}
/// vsdk.h's plist_remove.
#[inline(always)]
unsafe fn pl_remove<H: Head>(h: &H, e: *mut u8, n: usize, p: usize) {
    if h.get() == e {
        if rd32(e, n) == t32(e) {
            wr32(e, n, 0);
            wr32(e, p, 0);
            h.set(null_mut());
            return;
        }
        h.set(p32(rd32(e, n)));
    }
    let prev = p32(rd32(e, p));
    wr32(prev, n, rd32(e, n));
    let next = p32(rd32(e, n));
    wr32(next, p, rd32(e, p));
    wr32(e, n, 0);
    wr32(e, p, 0);
}

const EFFECT_MEM_CPP: *const c_char = cs!("D:\\projects\\Summoner\\pccode\\vsdk\\geom\\effect_mem.cpp");
const DELIMS: *const c_char = cs!(" \r\n\t:,");

// ---- The functions, in address order --------------------------------------------------------------------------------------

/// 0x51bd90
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_cmd_show_effect_mem() {
    count(F_CMD_SHOW);
    rs_effect_mem_effects_show_memory_usage();
}

/// 0x51bda0
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_effect_base_alloc_stream_buffer(index: c_int) -> *mut c_char {
    count(F_ALLOC_STREAM_BUFFER);
    let b = base_rec(index as isize);
    if (*b).bits & (B_RESIDENT | B_STREAMED) != 0 {
        return null_mut();
    }
    let mut buf = p32((*b).data);
    if buf.is_null() {
        // new char[b->size + b->table_size]: the 23-bit field promotes to int, the sum converts to size_t.
        let n = ((*b).bits & B_SIZE) as i32;
        buf = rs_effect_mem_cb_new_chars(n.wrapping_add((*b).table_size));
        (*b).data = t32(buf);
        if buf.is_null() {
            *users(index as isize) = (*users(index as isize)).wrapping_sub(1);
            return null_mut();
        }
    }
    if (*b).bits & B_CUTSCENE == 0 {
        let aligned = rs_effect_mem_align_up_64((((*b).bits & B_SIZE) as i32).wrapping_add((*b).table_size));
        let limit: u32 = match cat((*b).bits) {
            CAT_PRELOAD => EFFECTS_PRELOAD_SIZE,
            CAT_CUTSCENE => EFFECTS_CUTSCENE_SIZE as u32,
            _ => {
                if (*b).bits & B_BIG != 0 {
                    BIG_SLOT_SIZE as u32
                } else {
                    STREAM_SLOT_SIZE as u32
                }
            }
        };
        effects_mempool.offset = 0;
        // PTR32 + int: the 64-bit build adds in 32 bits (Observed in clang's output), then zero-extends.
        effects_mempool.destination = p32((*b).data.wrapping_add(aligned as u32));
        effects_mempool.size = limit.wrapping_sub(aligned as u32);
    }
    (*b).bits |= B_STREAMED;
    buf as *mut c_char
}

/// 0x51be80
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_align_up_64(value: c_int) -> c_int {
    count(F_ALIGN_UP_64);
    let rem = value & 0x3f;
    if rem != 0 {
        return value.wrapping_sub(rem).wrapping_add(0x40);
    }
    value
}

/// 0x51bea0
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_effect_base_finish_stream(index: c_int) {
    count(F_FINISH_STREAM);
    let b = base_rec(index as isize);
    if (*b).bits & B_RESIDENT == 0 && (*b).bits & B_STREAMED != 0 {
        *users(index as isize) = 0;
        let data = p32((*b).data);
        rs_effect_mem_effect_base_relocate(b, data, p32((*b).data.wrapping_add((*b).table_size as u32)));
        let mp = addr_of_mut!(effects_mempool);
        if (*mp).size.wrapping_sub((*mp).offset) >= 0x40 && (*mp).offset & 0x3f != 0 {
            (*mp).offset = (*mp).offset.wrapping_add((((*mp).offset as i32).wrapping_neg() & 0x3f) as u32);
        }
        (*b).bits = ((*b).bits & !B_STREAMED) | B_PENDING | B_RESIDENT;
    }
}

/// 0x51bf20
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_vfx_preload_by_name(name: *const c_char) -> c_int {
    count(F_PRELOAD_BY_NAME);
    let id = rs_effect_mem_vfx_find_name(name);
    if id < 0 {
        return -1;
    }
    let index = *rec_index(id as isize) as c_int;
    let b = base_rec(index as isize);
    if (*b).bits & (B_RESIDENT | B_STREAMED) != 0 {
        return 0;
    }
    rs_effect_mem_rfx_preload(index)
}

/// 0x51bf70
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_vfx_find_name(path: *const c_char) -> c_int {
    count(F_FIND_NAME);
    let mut path = path;
    if !path.is_null() {
        let p = strrchr(path, b'\\' as c_int);
        if !p.is_null() {
            path = p.add(1);
        }
        let mut i: u32 = 0;
        while i < effects_num_names as u32 {
            if _stricmp(path, name_at(i as isize)) == 0 {
                return i as c_int;
            }
            i = i.wrapping_add(1);
        }
    }
    -1
}

/// 0x51bfd0
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_rfx_preload(index: c_int) -> c_int {
    count(F_RFX_PRELOAD);
    let b = base_rec(index as isize);
    if (*b).bits & B_RESIDENT != 0 {
        return 0;
    }
    if rs_effect_mem_cb_queue_contains(p32((*b).name) as *const c_char) != 0 {
        return 0;
    }
    printf!(cs!("*************** ADD STREAMING EFFECT *****************\n"));
    let (mut num_nodes, mut table_size, mut size, mut version): (c_int, c_int, c_int, c_int) = (0, 0, 0, 0);
    rs_effect_mem_cb_base_read(index as u32, &mut num_nodes, &mut table_size, &mut size, &mut version);

    let mut pool: *mut Mempool;
    if cat((*b).bits) == CAT_PRELOAD {
        pool = addr_of_mut!(effects_mempool);
    } else {
        pool = rs_effect_mem_cb_get_current_mempool();
        if pool.is_null() {
            pool = match cat((*b).bits) {
                CAT_LEVEL => addr_of_mut!(level_mempool),
                CAT_CHARACTER => addr_of_mut!(summon_mempool),
                _ => addr_of_mut!(effects_mempool),
            };
        }
    }
    if !pool.is_null() {
        printf!(cs!("Going into pool %s\n"), (*pool).name.as_ptr());
    }

    (*b).bits &= !B_LEVEL;
    let mut buf_size: u32 = 0;
    let mut offset: u32 = 0;
    if rs_effect_mem_effect_base_queue_stream(index, &mut buf_size, &mut offset, false, pool) != 0 {
        return -1;
    }
    let total = buf_size.wrapping_add(offset);
    (*b).data = 0;

    if pool == addr_of_mut!(effects_mempool) {
        printf!(cs!("AS 0\n"));
        if cat((*b).bits) == CAT_PRELOAD {
            printf!(cs!("AS 1\n"));
            (*b).data = t32(mem_buffer());
            if total > EFFECTS_PRELOAD_SIZE {
                loop {
                    rs_effect_mem_cb_debug_error(
                        EFFECT_MEM_CPP,
                        1095,
                        cs!("Preload.rfx is too big for the current preload size! I refuse to run!\n"),
                    );
                }
            }
        } else {
            (*b).bits &= !B_CUTSCENE;
            if total <= BIG_SLOT_SIZE as u32 && cat((*b).bits) != CAT_CUTSCENE {
                if total > STREAM_SLOT_SIZE as u32 {
                    printf!(cs!("AS 4 (%x)\n"), t32(b as *const u8));
                    let slot = rs_effect_mem_effects_alloc_stream_slot(index);
                    if slot >= 0 {
                        (*b).data = t32(rs_effect_mem_effects_preload_slot_ptr(slot) as *const u8);
                        (*b).bits |= B_BIG;
                    } else {
                        printf!(cs!("AS 4b\n"));
                    }
                } else {
                    printf!(cs!("AS 5\n"));
                    let slot = rs_effect_mem_effects_find_stream_slot(index);
                    if slot >= 0 {
                        printf!(cs!("AS 6 (%x)\n"), t32(b as *const u8));
                        (*b).data = t32(rs_effect_mem_effects_stream_slot_ptr(slot) as *const u8);
                        (*b).bits &= !B_BIG;
                    } else {
                        let slot = rs_effect_mem_effects_alloc_stream_slot(index);
                        if slot >= 0 {
                            printf!(cs!("AS 7 (%x)\n"), t32(b as *const u8));
                            (*b).data = t32(rs_effect_mem_effects_preload_slot_ptr(slot) as *const u8);
                            (*b).bits |= B_BIG;
                        } else {
                            printf!(cs!("AS AIEEEEEEEEEEE\n"));
                        }
                    }
                }
            } else {
                printf!(cs!("AS 2\n"));
                if cat((*b).bits) == CAT_CUTSCENE {
                    (*b).bits &= !B_BIG;
                    if effects_preload_count != 0 {
                        (*b).data = t32(effects_mempool.destination.add(effects_mempool.offset as usize));
                    } else {
                        let sb = addr_of_mut!(effects_stream_slots_b_saved) as *mut i32;
                        for i in 0..NUM_BIG_SLOTS {
                            *sb.add(i) = *slots_b().add(i);
                            if *slots_b().add(i) >= 0 {
                                rs_effect_mem_effect_base_release(*slots_b().add(i));
                                *slots_b().add(i) = -1;
                            }
                        }
                        let ss = addr_of_mut!(effects_stream_slots_saved) as *mut i32;
                        for i in 0..NUM_STREAM_SLOTS {
                            *ss.add(i) = *slots().add(i);
                            if *slots().add(i) >= 0 {
                                rs_effect_mem_effect_base_release(*slots().add(i));
                                *slots().add(i) = -1;
                            }
                        }
                        (*b).data = t32(stream_buffer());
                    }
                    effects_preload_count = effects_preload_count.wrapping_add(1);
                } else {
                    printf!(cs!("AS 3\n"));
                    return -1;
                }
            }
        }
        if (*b).data == 0 {
            return -1;
        }
        effects_mempool.destination = p32((*b).data);
        effects_mempool.size = 0;
        effects_mempool.offset = 0;
    } else {
        printf!(cs!("AS 9\n"));
        (*b).bits = ((*b).bits & !B_BIG) | B_CUTSCENE;
    }

    if rs_effect_mem_effect_base_queue_stream(index, &mut buf_size, &mut offset, true, pool) != 0 {
        return -1;
    }
    *users(index as isize) = (*users(index as isize)).wrapping_add(1);
    0
}

/// 0x51c370
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_effect_base_release(index: c_int) {
    count(F_RELEASE);
    let b = base_rec(index as isize);
    (*b).bits &= !B_RESIDENT;
    (*b).data = 0;
    if cat((*b).bits) == CAT_CUTSCENE && effects_preload_count != 0 && {
        effects_preload_count = effects_preload_count.wrapping_sub(1);
        effects_preload_count == 0
    } {
        let sb = addr_of_mut!(effects_stream_slots_b_saved) as *mut i32;
        for i in 0..NUM_BIG_SLOTS {
            if *sb.add(i) >= 0 {
                rs_effect_mem_effect_base_load(*sb.add(i));
            }
        }
        let ss = addr_of_mut!(effects_stream_slots_saved) as *mut i32;
        for i in 0..NUM_STREAM_SLOTS {
            if *ss.add(i) >= 0 {
                rs_effect_mem_effect_base_load(*ss.add(i));
            }
        }
        rs_effect_mem_cb_bm_set_preload_on_load(1);
        let mut i: i32 = 0;
        while i < effects_num_names {
            let r = base_rec(*rec_index(i as isize) as isize);
            if (*r).bits & B_RESIDENT != 0 && (*base_rec(*rec_index(i as isize) as isize)).bits & B_PENDING != 0 {
                let v = rs_effect_mem_effect_get_base(i);
                if !v.is_null() {
                    rs_effect_mem_cb_load_bitmaps(v, -1);
                }
            }
            i += 1;
        }
        rs_effect_mem_cb_bm_set_preload_on_load(0);
        let mut i: i32 = 0;
        while i < effects_num_bases {
            let r = base_rec(i as isize);
            if (*r).bits & B_PENDING != 0 {
                (*r).bits &= !B_PENDING;
            }
            i += 1;
        }
    }
}

/// 0x51c490
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_effect_base_load(index: c_int) -> c_int {
    count(F_LOAD);
    let b = base_rec(index as isize);
    if (*b).bits & B_RESIDENT != 0 {
        return 0;
    }
    if rs_effect_mem_cb_stream_update() != 0 {
        return -1;
    }
    if (*b).bits & B_STREAMED == 0 {
        if (*b).version > 9 {
            return -1;
        }
        if (*b).version < 9 {
            return -1;
        }
        if rs_effect_mem_rfx_preload(index) != 0 {
            return -1;
        }
        rs_effect_mem_cb_stream_start();
    }
    while rs_effect_mem_cb_stream_update() == 1 {}
    rs_effect_mem_cb_stream_reset();
    0
}

/// 0x51c520: six slots, the index masked with 5 (slots 0, 1, 4, 5), as the original.
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_effects_alloc_stream_slot(base: c_int) -> c_int {
    count(F_ALLOC_SLOT);
    let next = effects_stream_slot_b_next;
    let mut i = next;
    while i < next.wrapping_add(NUM_BIG_SLOTS as i32) {
        let slot = i & 5;
        if *slots_b().offset(slot as isize) == -1 {
            *slots_b().offset(slot as isize) = base;
            effects_stream_slot_b_next = (slot + 1) & 5;
            return slot;
        }
        i += 1;
    }
    let mut i = next;
    while i < next.wrapping_add(NUM_BIG_SLOTS as i32) {
        let slot = i & 5;
        let v = *slots_b().offset(slot as isize);
        if *users(v as isize) == 0 {
            rs_effect_mem_effect_base_release(v);
            *slots_b().offset(slot as isize) = base;
            effects_stream_slot_b_next = (slot + 1) & 5;
            return slot;
        }
        i += 1;
    }
    -1
}

/// 0x51c5c0: eight slots scanned six at a time with mask 7; the cursor masked with 5.
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_effects_find_stream_slot(base: c_int) -> c_int {
    count(F_FIND_SLOT);
    let next = effects_stream_slot_next;
    let mut i = next;
    while i < next.wrapping_add(6) {
        let slot = i & 7;
        if *slots().offset(slot as isize) == -1 {
            *slots().offset(slot as isize) = base;
            effects_stream_slot_next = (slot + 1) & 5;
            return slot;
        }
        i += 1;
    }
    let mut i = next;
    while i < next.wrapping_add(6) {
        let slot = i & 7;
        let v = *slots().offset(slot as isize);
        if *users(v as isize) == 0 {
            rs_effect_mem_effect_base_release(v);
            *slots().offset(slot as isize) = base;
            effects_stream_slot_next = (slot + 1) & 5;
            return slot;
        }
        i += 1;
    }
    -1
}

/// 0x51c660
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_effects_preload_slot_ptr(slot: c_int) -> *mut c_char {
    count(F_PRELOAD_SLOT_PTR);
    stream_buffer()
        .offset((NUM_STREAM_SLOTS as i32 * STREAM_SLOT_SIZE) as isize)
        .offset(slot.wrapping_mul(BIG_SLOT_SIZE) as isize) as *mut c_char
}

/// 0x51c680
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_effects_stream_slot_ptr(slot: c_int) -> *mut c_char {
    count(F_STREAM_SLOT_PTR);
    stream_buffer().offset(slot.wrapping_mul(STREAM_SLOT_SIZE) as isize) as *mut c_char
}

/// 0x51c6a0: *out_offset is always 0.
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_effect_base_queue_stream(
    index: c_int,
    out_size: *mut u32,
    out_offset: *mut u32,
    queue: bool,
    pool: *mut Mempool,
) -> c_int {
    count(F_QUEUE_STREAM);
    if index >= 0 && index < effects_num_bases {
        let b = base_rec(index as isize);
        *out_offset = 0;
        *out_size = rs_effect_mem_align_up_64((((*b).bits & B_SIZE) as i32).wrapping_add((*b).table_size)) as u32;
        if !queue || rs_effect_mem_cb_queue_add(p32((*b).name) as *const c_char, pool, null_mut()) != 0 {
            return 0;
        }
        return -1;
    }
    *out_offset = 0;
    *out_size = 0;
    -1
}

/// 0x51c720: the node index cached in effect_base_slot; the node pointer read before the range tests, and the
/// pointers compared as ints.
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_effect_get_base(id: c_int) -> *mut u8 {
    count(F_GET_BASE);
    let index = *rec_index(id as isize) as c_int;
    let b = base_rec(index as isize);
    if (*b).bits & B_RESIDENT == 0 {
        if effects_preload_count != 0 && (*b).bits & B_CUTSCENE == 0 && cat((*b).bits) != CAT_CUTSCENE {
            return null_mut();
        }
        if rs_effect_mem_effect_base_load(index) != 0 {
            return null_mut();
        }
    }
    if *name_slot(id as isize) == 0xff {
        let hash = rs_effect_mem_effects_hash_name(name_at(id as isize));
        let mut i: u32 = 0;
        while i < (*b).num_nodes as u32 {
            if rd32(p32((*b).data), i as usize * 8) as i32 == hash {
                *name_slot(id as isize) = i as u8;
                break;
            }
            i += 1;
        }
    }
    if *name_slot(id as isize) != 0xff {
        let slot = *name_slot(id as isize) as i32;
        // The C++ source reads the node before the range tests; the 64-bit build reads it after them (the read is
        // only used past them), so a table shorter than the cached slot is not read here either.
        if slot >= 0 && slot < (*b).num_nodes as i32 {
            let v = rd32(p32((*b).data), slot as usize * 8 + 4);
            if v != 0 && (v as i32) > ((*b).data as i32) {
            wr32(p32(v), 0x1c, cat((*b).bits));
            return p32(v);
            }
        }
    }
    null_mut()
}

/// 0x51c800
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_effects_get_num_bases() -> c_int {
    count(F_GET_NUM_BASES);
    effects_num_bases
}

/// 0x51c810
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_effects_find_base(name: *const c_char) -> c_int {
    count(F_FIND_BASE);
    let mut i: u32 = 0;
    while i < effects_num_bases as u32 {
        if _stricmp(name, p32((*base_rec(i as isize)).name) as *const c_char) == 0 {
            return i as c_int;
        }
        i += 1;
    }
    -1
}

/// 0x51c860
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_effect_base_set_info(index: u32, num_nodes: u16, table_size: c_int, size: c_int, version: u16) {
    count(F_SET_INFO);
    if index < effects_num_bases as u32 {
        let b = base_rec(index as isize);
        (*b).num_nodes = num_nodes;
        (*b).table_size = table_size;
        (*b).bits = ((*b).bits & !B_SIZE) | (size as u32 & B_SIZE);
        (*b).version = version;
    }
}

/// 0x51c9c0
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_vfx_preload(name: *const c_char, out_index: *mut c_int) -> *mut u8 {
    count(F_VFX_PRELOAD);
    let id = rs_effect_mem_vfx_find_name(name);
    if id < 0 {
        return null_mut();
    }
    if !out_index.is_null() {
        *out_index = id;
    }
    rs_effect_mem_effect_get_base(id)
}

/// 0x51c9f0 effect_base::relocate (thiscall in the original; the counter unsigned, data reread each pass).
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_effect_base_relocate(this: *mut EffectBase, base_addr: *mut u8, end: *mut u8) {
    count(F_BASE_RELOCATE);
    let mut i: u32 = 0;
    while i < (*this).num_nodes as u32 {
        rs_effect_mem_vfx_node_entry_relocate(p32((*this).data).add(i as usize * 8), base_addr, end);
        i += 1;
    }
}

/// 0x51ca30 vfx_node_entry::relocate: ptr_relocate of the node pointer (a 4-byte slot in the 64-bit build), then
/// the node's relocate_node with the two arguments swapped, as the original.
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_vfx_node_entry_relocate(this: *mut u8, base_addr: *mut u8, end: *mut u8) {
    count(F_ENTRY_RELOCATE);
    let v = rd32(this, 4);
    if v != 0 {
        wr32(this, 4, v.wrapping_add(base_addr as usize as u32));
    }
    rs_effect_mem_cb_relocate_node(p32(rd32(this, 4)), end, base_addr);
}

/// strcpy, counting a token too long for its slot (the copy is the original's, overflow included).
#[inline(always)]
unsafe fn copy_token(d: *mut c_char, s: *const c_char, room: usize) {
    if strlen(s) > room {
        count(E_PARSE_LONG_TOKEN);
    }
    strcpy(d, s);
}

/// 0x51ca60: a line of effects.arr; 0 with the names, -1 at the end of the file or for a line with more than 32
/// names (after writing names[32], as the original).
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_effects_parse_arr_line(
    f: *mut u8,
    line: *mut c_int,
    name: *mut c_char,
    category: *mut c_int,
    num: *mut u32,
    names: *mut c_char,
) -> c_int {
    count(F_PARSE_ARR_LINE);
    let mut buf = [0 as c_char; 0x400];
    *num = 0;
    while rs_effect_mem_cb_read_line(f, buf.as_mut_ptr(), 0x400, 0) != 0 {
        let p = strchr(buf.as_ptr(), b';' as c_int);
        if !p.is_null() {
            *p = 0;
        }
        *line = (*line).wrapping_add(1);
        let tok1 = strtok(buf.as_mut_ptr(), DELIMS);
        let tok2 = strtok(null_mut(), DELIMS);
        let tok3 = strtok(null_mut(), DELIMS);
        if tok1.is_null() || tok2.is_null() || tok3.is_null() {
            continue;
        }
        copy_token(name, tok1, 0x2c - 1);
        let c = if _stricmp(tok2, cs!("preload")) == 0 {
            1
        } else if _stricmp(tok2, cs!("cutscene")) == 0 {
            3
        } else if _stricmp(tok2, cs!("level")) == 0 {
            0
        } else if _stricmp(tok2, cs!("spell")) == 0 {
            2
        } else if _stricmp(tok2, cs!("character")) == 0 {
            5
        } else if _stricmp(tok2, cs!("summon")) == 0 {
            4
        } else {
            continue;
        };
        *category = c;

        copy_token(names.add(*num as usize * ARR_NAME_LEN), tok3, ARR_NAME_LEN - 1);
        while *num < MAX_ARR_NAMES {
            *num += 1;
            let tok = strtok(null_mut(), DELIMS);
            if tok.is_null() {
                return 0;
            }
            if *num == MAX_ARR_NAMES {
                count(E_PARSE_33_NAMES);
            }
            copy_token(names.add(*num as usize * ARR_NAME_LEN), tok, ARR_NAME_LEN - 1);
        }
        return -1;
    }
    -1
}

/// 0x51ccd0
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_effects_reset_level() {
    count(F_RESET_LEVEL);
    for i in 0..NUM_STREAM_SLOTS {
        *slots().add(i) = -1;
    }
    for i in 0..NUM_BIG_SLOTS {
        *slots_b().add(i) = -1;
    }
    let mut i: isize = 0;
    while i < MAX_EFFECT_BASES {
        let b = base_rec(i);
        (*b).bits &= !B_LEVEL;
        if cat((*b).bits) != CAT_PRELOAD && (*b).bits & B_RESIDENT != 0 {
            rs_effect_mem_effect_base_release(i as c_int);
            *users(i) = 0;
        }
        i += 1;
    }
    rs_effect_mem_effects_init_pools();
}

/// 0x51cd40
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_effects_init_pools() {
    count(F_INIT_POOLS);
    vfx_instance_free_list = null_mut();
    fx_rec98_free_list = null_mut();
    fx_rec30_free_list = null_mut();
    fx_rec2c_free_list = null_mut();
    fx_rec4c_free_list = null_mut();
    fx_rec28_list = null_mut();
    fx_recb0_list = null_mut();

    let a48 = addr_of_mut!(fx_rec48_array) as *mut u8;
    for i in 0..48 {
        let r = a48.add(i * 0x48);
        pl_append(&G(addr_of_mut!(vfx_instance_free_list)), r, 0x40, 0x44);
        wr32(r, 0x18, 0);
        wr32(r, 0x1c, 0);
        wr32(r, 0x20, 0);
        wr32(r, 0x28, 0);
        wr32(r, 0, rd32(r, 0) & !0x40);
    }
    let pools: [(*mut *mut u8, *mut u8, usize, usize, usize, usize); 6] = [
        (addr_of_mut!(fx_rec98_free_list), addr_of_mut!(fx_rec98_array) as *mut u8, 384, 0x98, 0x90, 0x94),
        (addr_of_mut!(fx_rec30_free_list), addr_of_mut!(fx_rec30_array) as *mut u8, 32, 0x30, 0x28, 0x2c),
        (addr_of_mut!(fx_rec2c_free_list), addr_of_mut!(fx_rec2c_array) as *mut u8, 64, 0x2c, 0x24, 0x28),
        (addr_of_mut!(fx_rec4c_free_list), addr_of_mut!(fx_rec4c_array) as *mut u8, 128, 0x4c, 0x44, 0x48),
        (addr_of_mut!(fx_rec28_list), addr_of_mut!(fx_rec28_array) as *mut u8, 6000, 0x28, 0x20, 0x24),
        (addr_of_mut!(fx_recb0_list), addr_of_mut!(fx_recb0_array) as *mut u8, 128, 0xb0, 0xa8, 0xac),
    ];
    for &(head, arr, n, size, nx, pv) in pools.iter() {
        for i in 0..n {
            pl_append(&G(head), arr.add(i * size), nx, pv);
        }
    }
}

/// 0x51d240: empty (the memory report compiled out).
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_effects_show_memory_usage() {
    count(F_SHOW_USAGE);
}

/// vfx_emitter_desc::get_length_seconds (vfx.h, inline) as the 64-bit build compiles it (since D27230 with the float 1/4800).
#[inline(always)]
unsafe fn length_seconds(desc: *mut u8) -> f32 {
    let rate = (desc.add(0x24) as *mut f32).read_unaligned() as f64;
    let frames = (desc.add(0x20) as *mut i32).read_unaligned() as f64;
    // D27230 (merge, 2026-12-15): the float constant 1/4800 widened, as the binary and the fixed vfx.h.
    ((rate + 1.0) * frames * ((1.0f32 / 4800.0f32) as f64)) as f32
}
#[inline(always)]
fn float_max(a: f32, b: f32) -> f32 {
    if a > b {
        a
    } else {
        b
    }
}

/// 0x51d250: an instance and its records from the free pools (each loop stops when its pool runs dry).
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_vfx_instance_create(base: *mut u8, a: c_int, flag: bool) -> *mut u8 {
    count(F_INSTANCE_CREATE);
    let vi = vfx_instance_free_list;
    if vi.is_null() {
        return null_mut();
    }
    pl_remove(&G(addr_of_mut!(vfx_instance_free_list)), vi, 0x40, 0x44);
    wr32(vi, 0, rd32(vi, 0) | 0x40);

    wr32(vi, 0x18, 0);
    let mut i = 0;
    while !fx_rec98_free_list.is_null() && i < rd16s(base, 4) {
        let node = fx_rec98_free_list;
        wr32(node, 0x1c, (rd32(node, 0x1c) & !(1 << 28)) | ((flag as u32) << 28));
        pl_remove(&G(addr_of_mut!(fx_rec98_free_list)), node, 0x90, 0x94);
        pl_append(&F(vi.add(0x18)), node, 0x90, 0x94);
        i += 1;
    }
    wr32(vi, 0x1c, 0);
    let mut i = 0;
    while !fx_rec30_free_list.is_null() && i < rd16s(base, 6) {
        let light = fx_rec30_free_list;
        pl_remove(&G(addr_of_mut!(fx_rec30_free_list)), light, 0x28, 0x2c);
        pl_append(&F(vi.add(0x1c)), light, 0x28, 0x2c);
        i += 1;
    }
    wr32(vi, 0x2c, 0);
    let mut i = 0;
    while !fx_rec4c_free_list.is_null() && i < rd16s(base, 0xc) {
        let r4c = fx_rec4c_free_list;
        rs_effect_mem_cb_rec4c_clear(r4c);
        pl_remove(&G(addr_of_mut!(fx_rec4c_free_list)), r4c, 0x44, 0x48);
        pl_append(&F(vi.add(0x2c)), r4c, 0x44, 0x48);
        i += 1;
    }
    (vi.add(0x14) as *mut f32).write_unaligned(0.0);
    wr32(vi, 0x20, 0);
    let mut i = 0;
    while !fx_recb0_list.is_null() && i < rd16s(base, 8) {
        let desc = p32(rd32(base, 0x28).wrapping_add((i as u32).wrapping_mul(0xe8)));
        let em = fx_recb0_list;
        pl_remove(&G(addr_of_mut!(fx_recb0_list)), em, 0xa8, 0xac);
        pl_append(&F(vi.add(0x20)), em, 0xa8, 0xac);
        let len = (vi.add(0x14) as *mut f32).read_unaligned();
        (vi.add(0x14) as *mut f32).write_unaligned(float_max(len, length_seconds(desc)));
        wr32(em, 0x9c, 0);
        let mut j = 0;
        while !fx_rec28_list.is_null() && j < (rd32(p32(rd32(base, 0x28).wrapping_add((i as u32).wrapping_mul(0xe8))), 0x1c) as i16) as i32 {
            let p = fx_rec28_list;
            // fixed8::set(-1.0f): (short)(int)(-1.0 * 256.0)
            (p as *mut i16).write_unaligned(-256);
            pl_remove(&G(addr_of_mut!(fx_rec28_list)), p, 0x20, 0x24);
            pl_append(&F(em.add(0x9c)), p, 0x20, 0x24);
            j += 1;
        }
        let num_links = (rd32(desc, 0x18) & 0x7fff_ffff) as i32;
        let mut k = 0;
        while k < num_links {
            let link = rd32(desc, 0xc + k as usize * 4);
            if link != 0 {
                let idx = ((link as i64 - rd32(base, 0x34) as i64) / 0xa0) as i32;
                let mut r4c = p32(rd32(vi, 0x2c));
                let mut j = 0;
                while !r4c.is_null() && j < idx {
                    r4c = p32(rd32(r4c, 0x44));
                    j += 1;
                }
                wr32(em, k as usize * 4, t32(r4c));
            } else {
                wr32(em, k as usize * 4, 0);
            }
            k += 1;
        }
        i += 1;
    }
    wr32(vi, 0x28, 0);
    let mut i = 0;
    while !fx_rec2c_free_list.is_null() && i < rd16s(base, 0xa) {
        let r2c = fx_rec2c_free_list;
        pl_remove(&G(addr_of_mut!(fx_rec2c_free_list)), r2c, 0x24, 0x28);
        pl_append(&F(vi.add(0x28)), r2c, 0x24, 0x28);
        i += 1;
    }

    let mut level = false;
    if (base.add(0x1c) as *mut i32).read_unaligned() == CAT_LEVEL as i32 {
        level = true;
        rs_effect_mem_cb_set_current_mempool(addr_of_mut!(level_mempool));
    }
    rs_effect_mem_cb_init_nodes(vi, base, a, level);
    if level {
        rs_effect_mem_cb_set_current_mempool(null_mut());
    }
    vi
}

/// 0x51d7b0: every list of a live instance back to its pool; the last user of a base may release it.
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_vfx_instance_free(vi: *mut u8) {
    count(F_INSTANCE_FREE);
    let index = (rd32(vi, 0) >> 9) as i32;
    if rd32(vi, 0) & 0x40 == 0 {
        return;
    }
    rs_effect_mem_cb_release_nodes(vi);
    pl_append(&G(addr_of_mut!(vfx_instance_free_list)), vi, 0x40, 0x44);
    wr32(vi, 0, rd32(vi, 0) & !0x40);

    loop {
        let node = p32(rd32(vi, 0x18));
        if node.is_null() {
            break;
        }
        if vfx_last_mesh_instance == node {
            vfx_last_mesh_instance = null_mut();
        }
        pl_remove(&F(vi.add(0x18)), node, 0x90, 0x94);
        pl_append(&G(addr_of_mut!(fx_rec98_free_list)), node, 0x90, 0x94);
    }
    loop {
        let light = p32(rd32(vi, 0x1c));
        if light.is_null() {
            break;
        }
        pl_remove(&F(vi.add(0x1c)), light, 0x28, 0x2c);
        pl_append(&G(addr_of_mut!(fx_rec30_free_list)), light, 0x28, 0x2c);
        rs_effect_mem_cb_free_light(light);
    }
    loop {
        let em = p32(rd32(vi, 0x20));
        if em.is_null() {
            break;
        }
        pl_remove(&F(vi.add(0x20)), em, 0xa8, 0xac);
        pl_append(&G(addr_of_mut!(fx_recb0_list)), em, 0xa8, 0xac);
        loop {
            let p = p32(rd32(em, 0x9c));
            if p.is_null() {
                break;
            }
            pl_remove(&F(em.add(0x9c)), p, 0x20, 0x24);
            pl_append(&G(addr_of_mut!(fx_rec28_list)), p, 0x20, 0x24);
        }
    }
    loop {
        let r4c = p32(rd32(vi, 0x2c));
        if r4c.is_null() {
            break;
        }
        pl_remove(&F(vi.add(0x2c)), r4c, 0x44, 0x48);
        pl_append(&G(addr_of_mut!(fx_rec4c_free_list)), r4c, 0x44, 0x48);
    }
    loop {
        let r2c = p32(rd32(vi, 0x28));
        if r2c.is_null() {
            break;
        }
        pl_remove(&F(vi.add(0x28)), r2c, 0x24, 0x28);
        pl_append(&G(addr_of_mut!(fx_rec2c_free_list)), r2c, 0x24, 0x28);
    }

    let rec = *rec_index(index as isize) as c_int;
    let u = users(rec as isize);
    *u = (*u).wrapping_sub(1);
    if *u == 0 {
        let b = base_rec(rec as isize);
        if (*b).bits & B_CUTSCENE != 0 {
            if (*b).bits & B_LEVEL == 0 {
                rs_effect_mem_effect_base_release(rec);
            }
        } else if cat((*b).bits) == CAT_CUTSCENE && effects_preload_count != 0 {
            rs_effect_mem_effect_base_release(rec);
        }
    }
}

/// 0x51db50: the low bit of each lower-cased character shifted in (high word) xor the sum of the characters.
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_effects_hash_name(name: *const c_char) -> c_int {
    count(F_HASH_NAME);
    let mut sum: i32 = 0;
    let mut bits: i32 = 0;
    let len = strlen(name) as i32;
    let mut i = 0;
    while i < len {
        let c = *name.offset(i as isize) as i32;
        bits = (tolower(c) & 1) | bits.wrapping_shl(1);
        sum = sum.wrapping_add(c);
        i += 1;
    }
    bits.wrapping_shl(16) ^ sum
}

/// 0x51dbb0: loads "preload.rfx" once (the loop runs on after a load) and marks the Effects mempool.
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_effects_load_preload_rfx() -> c_int {
    count(F_LOAD_PRELOAD_RFX);
    if !effects_preload_done {
        let mut i: u32 = 0;
        while i < effects_num_bases as u32 {
            let b = base_rec(i as isize);
            if (*b).bits & B_RESIDENT == 0 && _stricmp(cs!("preload.rfx"), p32((*b).name) as *const c_char) == 0 {
                if rs_effect_mem_effect_base_load(i as c_int) != 0 {
                    return -1;
                }
                effects_preload_done = true;
                effects_level_mem_mark = effects_mempool.offset as i32;
            }
            i += 1;
        }
    }
    0
}

/// 0x51dc20
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_effects_release_level_memory() {
    count(F_RELEASE_LEVEL_MEMORY);
    effects_mempool.offset = if effects_preload_done { effects_level_mem_mark as u32 } else { 0 };
    let off = effects_mempool.offset;
    rs_effect_mem_effects_release_range(mem_buffer().add(off as usize) as *mut c_char, (EFFECTS_MEM_SIZE.wrapping_sub(off as u64)) as i32);
}

/// 0x51dc50: releases the resident bases whose data lies inside [start, start + size) (signed offsets).
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_effects_release_range(start: *mut c_char, size: c_int) {
    count(F_RELEASE_RANGE);
    let mut i: u32 = 0;
    while i < effects_num_bases as u32 {
        let b = base_rec(i as isize);
        if (*b).bits & B_RESIDENT != 0 {
            let off = ((*b).data as i64).wrapping_sub(start as i64) as i32;
            if off >= 0 && off < size {
                rs_effect_mem_effect_base_release(i as c_int);
            }
        }
        i += 1;
    }
}

/// 0x51dca0 (no caller)
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_effects_stub_ret1() -> c_int {
    count(F_STUB_RET1);
    1
}

/// 0x51dcb0 (no caller): effect_bases indexed with the name index, as the original.
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_vfx_all_resident(names: *const *const c_char) -> c_int {
    count(F_ALL_RESIDENT);
    for i in 0..25 {
        let n = *names.add(i);
        if !n.is_null() {
            let id = rs_effect_mem_vfx_find_name(n);
            if id >= 0 && (*base_rec(id as isize)).bits & B_RESIDENT == 0 {
                return 0;
            }
        }
    }
    1
}

/// 0x51dd00: an instance of a named effect ("nar-", "mi-", "worl" names pass flag 1).
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_vfx_load(name: *const c_char, a: c_int) -> *mut u8 {
    count(F_VFX_LOAD);
    let mut prefix = [0 as c_char; 5];
    strncpy(prefix.as_mut_ptr(), name, 4);
    prefix[4] = 0;
    _strlwr(prefix.as_mut_ptr());
    let flag = strncmp(prefix.as_ptr(), cs!("nar-"), 4) == 0
        || strncmp(prefix.as_ptr(), cs!("mi-"), 3) == 0
        || strncmp(prefix.as_ptr(), cs!("worl"), 4) == 0;
    let mut index: c_int = 0;
    let base = rs_effect_mem_vfx_preload(name, &mut index);
    let mut vi = null_mut();
    if !base.is_null() {
        vi = rs_effect_mem_vfx_instance_create(base, a, flag);
        if !vi.is_null() {
            let rec = *rec_index(index as isize) as isize;
            let b = base_rec(rec);
            wr32(vi, 0, (rd32(vi, 0) & 0x1ff) | ((index as u32) << 9));
            core::ptr::copy_nonoverlapping(base.add(0x48), vi.add(0x30), 12);
            wr32(vi, 0x3c, rd32(base, 0x54));
            wr32(vi, 8, cat((*b).bits));
            // D24700: each bit sign-extended from 13 bits, then masked.
            let flags = rd16s(base, 0x18);
            let t = ((((flags & 4) << 3) as i16) >> 3) as i32;
            let u = ((((flags & 2) << 3) as i16) >> 3) as i32;
            wr32(vi, 0, (rd32(vi, 0) & !0x190) | ((((t & !3) | (u & !5)) << 6) as u32));
            rs_effect_mem_cb_bm_set_preload_on_load(1);
            rs_effect_mem_cb_load_bitmaps(base, -1);
            rs_effect_mem_cb_bm_set_preload_on_load(0);
            let u = users(*rec_index(index as isize) as isize);
            *u = (*u).wrapping_add(1);
            (*b).bits &= !B_PENDING;
        }
    }
    vi
}

/// 0x51de90: true for names that are not a base.
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_effects_base_is_resident(name: *const c_char) -> bool {
    count(F_BASE_IS_RESIDENT);
    let i = rs_effect_mem_effects_find_base(name);
    if i >= 0 && (i as u32) < effects_num_bases as u32 {
        return (*base_rec(i as isize)).bits & B_RESIDENT != 0;
    }
    true
}

/// 0x51dec0 (the record index is a byte: the < 0 test never fires).
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_effect_is_cutscene_base(name_index: c_int) -> bool {
    count(F_IS_CUTSCENE_BASE);
    let i = *rec_index(name_index as isize) as i32;
    if i >= 0 && i < effects_num_bases {
        return (*base_rec(i as isize)).bits & B_CUTSCENE != 0;
    }
    false
}

/// 0x51def0
#[no_mangle]
pub unsafe extern "C" fn rs_effect_mem_effects_release_cutscene_memory() {
    count(F_RELEASE_CUTSCENE_MEMORY);
    if effects_preload_count != 0 {
        rs_effect_mem_effects_release_range(stream_buffer() as *mut c_char, EFFECTS_CUTSCENE_SIZE);
    }
}

