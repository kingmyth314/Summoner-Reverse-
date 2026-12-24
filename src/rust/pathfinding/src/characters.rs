//! Round 3 of the parallel Rust port (2026-12-14): the module characters. **Rust owns the storage** of the character
//! pool `living_entity_pool` (game/living_entity.cpp, 0x8ed980 in Sum.exe), the data most of the game writes, and
//! its allocator `living_entity_create` (0x461b80). Design: src/rust/notes/characters-design.md; notes:
//! src/rust/notes/characters.md.
//!
//! - The pool is one `#[no_mangle] static mut` of 175 records of the 64-bit `Character` (2088 bytes, 8-aligned),
//!   16-byte aligned and zero (`.bss`), exported under the C++ name. The C++ constructs and destroys the records in
//!   it (placement new, living_entity.cpp at the array's old place) and every C++ unit reads and writes them through
//!   `Character *` as before. The Rust touches the records only through raw pointers (never a reference: C++ writes
//!   the memory behind every call).
//! - The field offsets the Rust uses are constants here; the C++ glue (`modern/rust_characters.cpp`) asserts them
//!   against `offsetof` at compile time (`engine/rust/characters_rust.h`) and against `rs_characters_layout` at the
//!   first frame.
//! - `living_entity_create`'s callees (`Character::init`, `ai_state::reset`, `Character::set_name`,
//!   `Character::find_ground`, `pf_find_nearest_navigable_point`, `vector3_to_string_buf`, `DebugError`) are C++,
//!   called through `rs_cb_characters_*` shims of the glue.
//!
//! Not compiled under `cargo test` (as combat): the module calls the game's C++ (7 shims, the two list sentinels),
//! which a unit-test binary does not link. Its test is tools/rust-characters-difftest.mjs (the C++ source against the
//! Rust through the real glue, with mocks of every callee) and the check build in the game.
#![cfg(not(test))]

use core::ffi::c_char;
use core::ptr::{addr_of, addr_of_mut};

// ---- The layout of the 64-bit Character (Observed with clang's offsetof, 2026-12-14; asserted by the glue) -------
pub const MAX_LIVING_ENTITIES: usize = 175;
pub const CHAR_SIZE: usize = 2088;
pub const CHAR_ALIGN: usize = 8;
pub const OFF_TYPE: usize = 24; // obj::type (int)
pub const OFF_POS: usize = 28; // obj::pos (vector3)
pub const OFF_POS_Y: usize = 32; // obj::pos.y (float)
pub const OFF_NAME: usize = 776; // char name[0x20]
pub const OFF_LIVE_NEXT: usize = 816; // Character *live_next
pub const OFF_AI_FLAGS: usize = 928; // ai.flags (unsigned int)
pub const OFF_GROUND_FACE: usize = 1774; // short ground_face
pub const OFF_LAYER: usize = 1776; // int layer
pub const OFF_INFO: usize = 1928; // char_info *info
pub const INFO_OFF_NAME: usize = 0; // char_info::name (const char *)
pub const INFO_OFF_SIZE: usize = 228; // char_info::size (int)
/// 175 x 2088 = 365,400 bytes, 8 mod 16: the 16-aligned type has 8 bytes of tail padding nothing reads.
pub const POOL_BYTES: usize = MAX_LIVING_ENTITIES * CHAR_SIZE;
pub const POOL_TYPE_BYTES: usize = 365_408;

/// The storage. C ABI name `living_entity_pool`; the C++ declares it `extern Character living_entity_pool[175]`.
#[repr(C, align(16))]
pub struct CharacterPool(pub [u8; POOL_BYTES]);
const _: () = assert!(core::mem::size_of::<CharacterPool>() == POOL_TYPE_BYTES);
const _: () = assert!(core::mem::align_of::<CharacterPool>() == 16 && 16 % CHAR_ALIGN == 0);
const _: () = assert!(POOL_BYTES == 365_400);

#[no_mangle]
pub static mut living_entity_pool: CharacterPool = CharacterPool([0; POOL_BYTES]);

// ---- Counters: one per function, then events ----------------------------------------------------------------------
pub const C_CREATE: usize = 0;
pub const C_FIRST_FREE: usize = 1;
pub const C_PICK_NAME: usize = 2;
pub const C_AUDIT: usize = 3;
pub const C_FN_COUNT: usize = 4;
/// Event: the pool was full (the C++ error loop, DebugError for ever).
pub const C_EV_FULL: usize = 4;
/// Event: a "<name>#<n>" of more than 63 characters (the C++'s `char name[64]` on the stack would overflow).
pub const C_EV_NAME_LONG: usize = 5;
pub const C_COUNT: usize = 6;
rs_counters!(rs_characters_counters, CharactersCounters, C_COUNT);

extern "C" {
    /// The list sentinel (a C++ Character, living_entity.cpp; not moved in this round).
    static mut living_list: u8;
    static mut living_list_inactive: u8;
    fn _stricmp(a: *const c_char, b: *const c_char) -> i32;
    fn rs_cb_characters_init(c: *mut u8, type_: i32, info_index: i32, pos: *const u8, orient: *const u8, a: bool, level: i32);
    fn rs_cb_characters_ai_reset(c: *mut u8);
    #[cfg_attr(feature = "retired_characters", link_name = "rs_char_records_set_name")] fn rs_cb_characters_set_name(c: *mut u8, name: *const c_char);
    #[cfg_attr(feature = "retired_characters", link_name = "rs_pf_find_nearest_navigable_point")] fn rs_cb_characters_find_nearest(pos: *mut u8, size: i32, layer: i32) -> bool;
    #[cfg_attr(feature = "retired_characters", link_name = "rs_char_motion_find_ground")] fn rs_cb_characters_find_ground(c: *mut u8);
    #[cfg_attr(feature = "retired_characters", link_name = "rs_parse_strings_vector3_to_string_buf")] fn rs_cb_characters_pos_to_string(dest: *mut c_char, size: i32, pos: *const u8, precision: i32);
    fn rs_cb_characters_error_full();
}

#[inline(always)]
unsafe fn pool() -> *mut u8 {
    addr_of_mut!(living_entity_pool) as *mut u8
}
#[inline(always)]
unsafe fn rd_i32(p: *const u8, off: usize) -> i32 {
    (p.add(off) as *const i32).read_unaligned()
}
#[inline(always)]
unsafe fn rd_ptr(p: *const u8, off: usize) -> *mut u8 {
    (p.add(off) as *const *mut u8).read_unaligned()
}

/// The free-slot scan of living_entity_create: the first record whose type is 0, or 175 when none is.
#[no_mangle]
pub unsafe extern "C" fn rs_characters_first_free() -> i32 {
    count(C_FIRST_FREE);
    let p = pool();
    let mut i = 0usize;
    while i < MAX_LIVING_ENTITIES {
        if rd_i32(p.add(i * CHAR_SIZE), OFF_TYPE) == 0 {
            break;
        }
        i += 1;
    }
    i as i32
}

/// sprintf(out, "%s#%d", name, n) into `out` (cap bytes, terminator included; a longer text is cut). Returns the
/// full length the C++ would have written (without the terminator).
unsafe fn format_name(out: &mut [u8], name: *const u8, n: i32) -> usize {
    let cap = out.len();
    let mut len = 0usize;
    let mut put = |b: u8, len: &mut usize| {
        if *len < cap - 1 {
            out[*len] = b;
        }
        *len += 1;
    };
    let mut k = 0usize;
    loop {
        let b = *name.add(k);
        if b == 0 {
            break;
        }
        put(b, &mut len);
        k += 1;
    }
    put(b'#', &mut len);
    // %d of an int: the sign, then the digits of the magnitude (as u32, so i32::MIN works).
    if n < 0 {
        put(b'-', &mut len);
    }
    let mut m = n.unsigned_abs();
    let mut digits = [0u8; 10];
    let mut d = 0usize;
    loop {
        digits[d] = b'0' + (m % 10) as u8;
        d += 1;
        m /= 10;
        if m == 0 {
            break;
        }
    }
    while d > 0 {
        d -= 1;
        put(digits[d], &mut len);
    }
    let end = if len < cap - 1 { len } else { cap - 1 };
    out[end] = 0;
    len
}

/// The unique-name search of living_entity_create: the first n from 1 up for which no record of `living_list`
/// (other than `skip`, which may be NULL) has the name "<info_name>#<n>" (case ignored, `_stricmp`). Writes the name
/// to `out` (cap bytes) and returns n.
#[no_mangle]
pub unsafe extern "C" fn rs_characters_pick_name(info_name: *const u8, skip: *const u8, out: *mut u8, cap: i32) -> i32 {
    count(C_PICK_NAME);
    let out = core::slice::from_raw_parts_mut(out, cap as usize);
    pick_name(info_name, skip, out)
}

unsafe fn pick_name(info_name: *const u8, skip: *const u8, out: &mut [u8]) -> i32 {
    let head = addr_of_mut!(living_list) as *mut u8;
    let mut n: i32 = 1;
    loop {
        let full = format_name(out, info_name, n);
        if full > 63 {
            count(C_EV_NAME_LONG);
        }
        let mut dup = false;
        let mut o = rd_ptr(head, OFF_LIVE_NEXT);
        while o != head {
            if o as *const u8 != skip && _stricmp(o.add(OFF_NAME) as *const c_char, out.as_ptr() as *const c_char) == 0 {
                dup = true;
                break;
            }
            o = rd_ptr(o, OFF_LIVE_NEXT);
        }
        if !dup {
            return n;
        }
        n = n.wrapping_add(1);
    }
}

/// living_entity_create (0x461b80): takes the first free pool record, initialises it, names it "<char_info
/// name>#<n>" with the first unused n, and unless it is a party member (type 7) or `placed`, moves it onto the
/// navigation mesh and the floor below. The position text of a failed floor search is formatted and not used.
#[no_mangle]
pub unsafe extern "C" fn rs_living_entity_create(
    type_: i32,
    info_index: i32,
    pos: *const u8,
    orient: *const u8,
    a: bool,
    layer: i32,
    level: i32,
    _unused: i32,
    placed: bool,
) -> *mut u8 {
    count(C_CREATE);
    let i = rs_characters_first_free();
    if i as usize == MAX_LIVING_ENTITIES {
        count(C_EV_FULL);
        // VSDK_ERROR: `for (;;) DebugError(...)`, so the slot past the pool is never used.
        loop {
            rs_cb_characters_error_full();
        }
    }
    let c = pool().add(i as usize * CHAR_SIZE);
    rs_cb_characters_init(c, type_, info_index, pos, orient, a, level);
    (c.add(OFF_LAYER) as *mut i32).write_unaligned(layer);
    rs_cb_characters_ai_reset(c);
    let t = rd_i32(c, OFF_TYPE);
    if t == 5 {
        let f = c.add(OFF_AI_FLAGS) as *mut u32;
        f.write_unaligned(f.read_unaligned() | 0x40);
    }
    if rd_i32(c, OFF_TYPE) == 4 {
        let f = c.add(OFF_AI_FLAGS) as *mut u32;
        f.write_unaligned(f.read_unaligned() | 0x40);
    }
    // The C++'s name buffer is 64 bytes; a longer text overflows its stack (counted). 256 here, so the name the C++
    // would pass on is passed on whole up to 255 characters.
    let mut name = [0u8; 256];
    let info = rd_ptr(c, OFF_INFO);
    pick_name(rd_ptr(info, INFO_OFF_NAME), core::ptr::null(), &mut name);
    rs_cb_characters_set_name(c, name.as_ptr() as *const c_char);
    if rd_i32(c, OFF_TYPE) == 7 || placed {
        return c;
    }
    let info = rd_ptr(c, OFF_INFO);
    rs_cb_characters_find_nearest(c.add(OFF_POS), rd_i32(info, INFO_OFF_SIZE), rd_i32(c, OFF_LAYER));
    let py = c.add(OFF_POS_Y) as *mut f32;
    // -ffp-eval-method=double: the sum in double, rounded at the store (the same as a float add).
    py.write_unaligned((py.read_unaligned() as f64 + 1.0) as f32);
    rs_cb_characters_find_ground(c);
    if (c.add(OFF_GROUND_FACE) as *const i16).read_unaligned() == -1 {
        let mut where_ = [0 as c_char; 64];
        rs_cb_characters_pos_to_string(where_.as_mut_ptr(), 0x40, pos, 1);
    }
    c
}

/// The layout the Rust uses, for the glue's runtime comparison with offsetof: size, align, then the offsets in the
/// order of the constants above, then the pool type's size and alignment. Returns the count written (at most cap).
#[no_mangle]
pub unsafe extern "C" fn rs_characters_layout(out: *mut i64, cap: i32) -> i32 {
    let v: [i64; 16] = [
        CHAR_SIZE as i64,
        CHAR_ALIGN as i64,
        OFF_TYPE as i64,
        OFF_POS as i64,
        OFF_POS_Y as i64,
        OFF_NAME as i64,
        OFF_LIVE_NEXT as i64,
        OFF_AI_FLAGS as i64,
        OFF_GROUND_FACE as i64,
        OFF_LAYER as i64,
        OFF_INFO as i64,
        INFO_OFF_NAME as i64,
        INFO_OFF_SIZE as i64,
        core::mem::size_of::<CharacterPool>() as i64,
        core::mem::align_of::<CharacterPool>() as i64,
        addr_of!(living_entity_pool) as i64,
    ];
    let n = if (cap as usize) < v.len() { cap as usize } else { v.len() };
    for (k, x) in v.iter().take(n).enumerate() {
        *out.add(k) = *x;
    }
    n as i32
}

/// The audit: the pool and both lists walked with the Rust's offsets. out[0] records in use (type != 0), [1]
/// living_list's length, [2] of those, pool records, [3] the sum of their slot indices + 1, [4]..[6] the same for
/// living_list_inactive, [7] 1 when a walk stopped at its cap (1000 steps: a broken list). Returns 8.
#[no_mangle]
pub unsafe extern "C" fn rs_characters_audit(out: *mut i64) -> i32 {
    count(C_AUDIT);
    let p = pool();
    let mut used = 0i64;
    for i in 0..MAX_LIVING_ENTITIES {
        if rd_i32(p.add(i * CHAR_SIZE), OFF_TYPE) != 0 {
            used += 1;
        }
    }
    *out = used;
    let mut capped = 0i64;
    let heads = [addr_of_mut!(living_list) as *mut u8, addr_of_mut!(living_list_inactive) as *mut u8];
    for (h, &head) in heads.iter().enumerate() {
        let (mut len, mut in_pool, mut sum) = (0i64, 0i64, 0i64);
        let mut o = rd_ptr(head, OFF_LIVE_NEXT);
        let mut steps = 0;
        while o != head && !o.is_null() {
            if steps == 1000 {
                capped = 1;
                break;
            }
            steps += 1;
            len += 1;
            let d = (o as usize).wrapping_sub(p as usize);
            if (o as usize) >= (p as usize) && d < POOL_BYTES && d % CHAR_SIZE == 0 {
                in_pool += 1;
                sum += (d / CHAR_SIZE) as i64 + 1;
            }
            o = rd_ptr(o, OFF_LIVE_NEXT);
        }
        *out.add(1 + h * 3) = len;
        *out.add(2 + h * 3) = in_pool;
        *out.add(3 + h * 3) = sum;
    }
    *out.add(7) = capped;
    8
}

// ---- The constructor's and the destructor's bodies (round 15, 2026-12-23; link-build --retire characters) -------------
// Called by the public C++ constructor and destructor (modern/rust_characters.cpp) after the base's and the members'
// constructors, before the members' destructors (both empty). Without --retire the C++ bodies run (living_entity.cpp).

/// Character::Character 0x44e060: the record is free.
#[no_mangle]
pub unsafe extern "C" fn rs_characters_ctor(c: *mut u8) {
    (c.add(OFF_TYPE) as *mut i32).write_unaligned(0);
}

/// Character::~Character 0x44e150: the same store.
#[no_mangle]
pub unsafe extern "C" fn rs_characters_dtor(c: *mut u8) {
    (c.add(OFF_TYPE) as *mut i32).write_unaligned(0);
}
