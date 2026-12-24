//! Round 2 of the parallel Rust port (2026-12-13): vsdk/unnamed_localize_0x503f60.cpp, the string table and the name
//! tables (strings.tbl, item / quest / topic / script names), the language switch and the charset remap.
//! Notes: src/rust/notes/localize.md. Glue: src/decomp/modern/rust_localize.cpp.
//!
//! **This module owns its data** (the round's test of moving data ownership to Rust): the text buffer, the string
//! pool, the two node pools, the four hash tables, the language table and the flags are Rust statics, and the
//! `--rust` exe has no C++ definition of any of them (the unit compiles to nothing there). The two globals other units
//! read directly are exported under their C names: `localize_strings` (every XSTR) and `localize_french_punct`
//! (gr_font). Every address handed out is inside a Rust static, so it never moves; the level pool is reset only by
//! `clear_level` (from `level_init`), as the C++'s is, and nothing else is ever freed, so a pointer lives exactly as
//! long as the C++'s did.
//!
//! The check build (`--rust-check`) runs two live instances: the C++ one (the unit's statics renamed `cpp_*`) and this
//! one. The C++ instance writes the public `localize_strings` / `localize_french_punct` (whose storage is this
//! module's), so every caller, XSTR readers included, sees the C++ instance's data; this instance then works on a
//! private shadow table and flag (`rs_localize_set_shadow(1)`, set by the check glue before the first call) and prints
//! nothing (the C++ instance prints). The glue compares the two by content.
//!
//! File loading goes through the glue's shims to the C++ file layer (TextFile); the C runtime's `tolower`, `strtol` and
//! `_stricmp` are called as the C++ calls them, so locale and edge cases are the same.
//!
//! Undefined behaviour of the original, settled here (the C++ reads or writes out of bounds; the Rust stays in bounds
//! and agrees with the C++ wherever the C++ is defined): see the notes, "Pre-port check", step 3.

#![allow(non_upper_case_globals)]

use core::ffi::c_char;
use core::ptr::{addr_of, addr_of_mut, null_mut};

// The functions, in the unit's address order (the glue's fn_names follow it).
pub const C_UNESCAPE: usize = 0;
pub const C_STRDUP: usize = 1;
pub const C_TABLE_ADD: usize = 2;
pub const C_SET_STRING_RAW: usize = 3;
pub const C_TABLE_LOOKUP: usize = 4;
pub const C_HASH: usize = 5;
pub const C_LOAD_STRINGS: usize = 6;
pub const C_SET_STRING: usize = 7;
pub const C_PARSE_STRING_LINE: usize = 8;
pub const C_LOAD_NAMES: usize = 9;
pub const C_LOAD_NON_LEVEL: usize = 10;
pub const C_ADD_IF_MISSING: usize = 11;
pub const C_LOAD_LEVEL_TABLE: usize = 12;
pub const C_CLEAR_LEVEL: usize = 13;
pub const C_LEVEL_INIT: usize = 14;
pub const C_INIT: usize = 15;
pub const C_TOPIC_NAME: usize = 16;
pub const C_ITEM_NAME: usize = 17;
pub const C_STUB_RET0: usize = 18;
pub const C_QUEST_NAME: usize = 19;
pub const C_SCRIPT_NAME: usize = 20;
pub const C_SET_LANGUAGE: usize = 21;
pub const C_GET_LANGUAGE_NAME_BUF: usize = 22;
pub const C_GET_LANGUAGE_CODE_BUF: usize = 23;
pub const C_REMAP_CHARSET: usize = 24;
pub const C_GET_STRING_PTR: usize = 25;
pub const C_STRING_OR_INVALID: usize = 26;
pub const C_GET_LANGUAGE_NAME: usize = 27;
pub const C_COUNT: usize = 28;

rs_counters!(rs_localize_counters, LocalizeCounters, C_COUNT);

// ---- The data ---------------------------------------------------------------------------------------------------------

/// localize_node (vsdk/localize/localize.h): 12 bytes in the 32-bit build, 24 in the 64-bit one; the pools round it to
/// 16 / 32 bytes as the C++'s Mempool does.
#[repr(C)]
pub struct Node {
    pub hash: i32,
    pub text: *mut u8,
    pub next: *mut Node,
}
#[cfg(target_pointer_width = "64")]
const _: () = assert!(core::mem::size_of::<Node>() == 24 && core::mem::offset_of!(Node, text) == 8 && core::mem::offset_of!(Node, next) == 16);
#[cfg(target_pointer_width = "32")]
const _: () = assert!(core::mem::size_of::<Node>() == 12);

pub const TABLE_SIZE: usize = 0xfd;
pub const STRING_COUNT: usize = 1000;
const TEXT_SIZE: usize = 0xa000;
const STRING_POOL_SIZE: usize = 0xa800;
// POOL64: the 64-bit build doubles the two node pools (vsdk.h), as the C++ unit's buffers.
#[cfg(target_pointer_width = "64")]
const POOL_SCALE: usize = 2;
#[cfg(target_pointer_width = "32")]
const POOL_SCALE: usize = 1;
const LEVEL_POOL_SIZE: usize = 0x2800 * POOL_SCALE;
const NON_LEVEL_POOL_SIZE: usize = 0x3800 * POOL_SCALE;

pub const LANGUAGE_ENGLISH: i32 = 0;
pub const LANGUAGE_GERMAN: i32 = 1;
pub const LANGUAGE_FRENCH: i32 = 2;
pub const LEVEL_TOPICS: i32 = 0;
pub const LEVEL_SCRIPTS: i32 = 3;

/// The public string table (`extern char *localize_strings[1000]`), 16-byte aligned because clang assumes that of an
/// extern array of 16 bytes or more.
#[repr(C, align(16))]
pub struct StringTable(pub [*mut u8; STRING_COUNT]);
#[no_mangle]
pub static mut localize_strings: StringTable = StringTable([null_mut(); STRING_COUNT]);
/// gr_font reads it (French spacing before : ? !).
#[no_mangle]
pub static mut localize_french_punct: i32 = 0;

// The check build's private copies of the two public globals (this instance's, while the C++ one owns the public ones).
static mut SHADOW: bool = false;
static mut SHADOW_STRINGS: StringTable = StringTable([null_mut(); STRING_COUNT]);
static mut SHADOW_FRENCH_PUNCT: i32 = 0;

#[repr(C, align(16))]
struct Buf<const N: usize>([u8; N]);

/// The strings.tbl text buffer, plus a spare 16 bytes. The C++'s room test lets an empty string's terminator land one
/// byte past the 0xa000 (into the next variable), after which every later slot points two bytes past the end, where
/// the C++ reads whatever variable follows; here the terminator lands in the spare bytes and those slots read "" from
/// them (they are never written otherwise). The check glue compares such slots by offset only.
static mut TEXT: Buf<{ TEXT_SIZE + 16 }> = Buf([0; TEXT_SIZE + 16]);
/// StringPool(0xa800): the non-level pool's strings (the C++ allocates it with new at start-up).
static mut STRING_POOL: Buf<STRING_POOL_SIZE> = Buf([0; STRING_POOL_SIZE]);
/// The two Mempools' buffers ("loc: non-level" holds its nodes, "loc: level" nodes and strings).
static mut NON_LEVEL_POOL: Buf<NON_LEVEL_POOL_SIZE> = Buf([0; NON_LEVEL_POOL_SIZE]);
static mut LEVEL_POOL: Buf<LEVEL_POOL_SIZE> = Buf([0; LEVEL_POOL_SIZE]);

/// The four hash tables (topic, script, quest, item: the `rs_localize_table` order).
#[repr(C, align(16))]
pub struct Tables(pub [[*mut Node; TABLE_SIZE]; 4]);
static mut TABLES: Tables = Tables([[null_mut(); TABLE_SIZE]; 4]);
pub const T_TOPIC: usize = 0;
pub const T_SCRIPT: usize = 1;
pub const T_QUEST: usize = 2;
pub const T_ITEM: usize = 3;

/// The scalar state, in one record the check glue reads (engine/rust/localize_rust.h mirrors it).
#[repr(C)]
pub struct State {
    pub language: i32,
    pub is_german: i32,
    pub is_english: i32,
    pub pools_created: i32,
    pub strings_loaded: i32,
    pub level_loading: i32,
    pub names1_loaded: i32,
    pub names2_loaded: i32,
    pub level_loaded: i32,
    pub max_string_id: i32,
    /// localize_current_pool: 0 NULL, 1 the non-level pool, 2 the level pool.
    pub current_pool: i32,
    /// localize_pool_used - the text buffer.
    pub text_used: u32,
    pub string_pool_length: i32,
    pub string_pool_count: i32,
    /// Mempool size / offset (the size is 0 until localize_init's first Copy, as the zeroed C++ object).
    pub non_level_size: u32,
    pub non_level_offset: u32,
    pub level_size: u32,
    pub level_offset: u32,
}
static mut S: State = State {
    language: 0,
    is_german: 0,
    is_english: 1,
    pools_created: 0,
    strings_loaded: 0,
    level_loading: 0,
    names1_loaded: 0,
    names2_loaded: 0,
    level_loaded: 0,
    max_string_id: 0,
    current_pool: 0,
    text_used: 0,
    string_pool_length: 0,
    string_pool_count: 0,
    non_level_size: 0,
    non_level_offset: 0,
    level_size: 0,
    level_offset: 0,
};
const POOL_NONE: i32 = 0;
const POOL_NON_LEVEL: i32 = 1;
const POOL_LEVEL: i32 = 2;

/// localize_language_info: name[0x21], code[0x21].
#[repr(C)]
pub struct LanguageInfo {
    pub name: [u8; 0x21],
    pub code: [u8; 0x21],
}
const _: () = assert!(core::mem::size_of::<LanguageInfo>() == 0x42);
const fn fixed<const N: usize>(s: &[u8]) -> [u8; N] {
    let mut a = [0u8; N];
    let mut i = 0;
    while i < s.len() {
        a[i] = s[i];
        i += 1;
    }
    a
}
static mut LANGUAGE_NAMES: [LanguageInfo; 3] = [
    LanguageInfo { name: fixed(b"English"), code: fixed(b"") },
    LanguageInfo { name: fixed(b"German"), code: fixed(b"gr") },
    LanguageInfo { name: fixed(b"French"), code: fixed(b"fr") },
];
/// The fixed topic pair of load_level_table: [0] the English key, [language] the translation.
static FAREWELL: [[u8; 20]; 3] = [fixed(b"\"Farewell.\""), fixed(b"\"Leb wohl.\""), fixed(b"\"Au revoir.\"")];
/// The "INVALID" the C++ returns as a literal (callers must not write it; nor may they write the C++'s).
static mut INVALID: [u8; 8] = *b"INVALID\0";

// ---- Calls out of the unit ----------------------------------------------------------------------------------------------

extern "C" {
    // The C runtime, as the C++ calls it (C's long is 32 bits on Windows).
    fn tolower(c: i32) -> i32;
    fn _stricmp(a: *const c_char, b: *const c_char) -> i32;
    fn abort() -> !;
    // The file layer (modern/rust_localize.cpp): a TextFile constructed and opened, its members, closed and destroyed.
    fn rs_cb_localize_tf_open(name: *const u8) -> *mut u8;
    fn rs_cb_localize_tf_close(tf: *mut u8);
    #[cfg_attr(feature = "retired_localize", link_name = "rs_parse_strings_Rewind")] fn rs_cb_localize_tf_rewind(tf: *mut u8);
    fn rs_cb_localize_tf_skip_to(tf: *mut u8, s: *const u8) -> i32;
    #[cfg_attr(feature = "retired_localize", link_name = "rs_parse_strings_SkipToNextLine")] fn rs_cb_localize_tf_skip_to_next_line(tf: *mut u8);
    #[cfg_attr(feature = "retired_localize", link_name = "rs_parse_strings_Expect")] fn rs_cb_localize_tf_expect(tf: *mut u8, s: *const u8);
    fn rs_cb_localize_tf_accept(tf: *mut u8, s: *const u8) -> i32;
    #[cfg_attr(feature = "retired_localize", link_name = "rs_parse_strings_ParseInt")] fn rs_cb_localize_tf_parse_int(tf: *mut u8) -> i32;
    fn rs_cb_localize_tf_parse_string(tf: *mut u8, dest: *mut u8, size: i32, open: i32, close: i32) -> i32;
    // printf("Setting language to %s\n") / printf("!!!Not found!!! section: %s in file: %s\n").
    fn rs_cb_localize_print_language(name: *const u8);
    fn rs_cb_localize_print_not_found(section: *const u8, filename: *const u8);
    // StringPool::Add's VSDK_ERROR("Length of string pool exceeded."): does not return.
    fn rs_cb_localize_string_pool_full();
}
use crate::glue::cfmt::strtol;

// ---- Small helpers ---------------------------------------------------------------------------------------------------

/// strlen; a NULL string is where the C++ would fault, so the Rust ends the game there too.
unsafe fn strlen(s: *const u8) -> usize {
    if s.is_null() {
        abort();
    }
    let mut n = 0;
    while *s.add(n) != 0 {
        n += 1;
    }
    n
}
unsafe fn strcpy(d: *mut u8, s: *const u8) {
    let mut i = 0;
    loop {
        let c = *s.add(i);
        *d.add(i) = c;
        if c == 0 {
            break;
        }
        i += 1;
    }
}
/// strcpy into a fixed buffer, truncated (the C++ overflows its stack buffer for names that do not fit: settled).
fn copy_into(d: &mut [u8], at: usize, s: *const u8) -> usize {
    let mut i = at;
    unsafe {
        let mut k = 0;
        while *s.add(k) != 0 && i + 1 < d.len() {
            d[i] = *s.add(k);
            i += 1;
            k += 1;
        }
    }
    d[i] = 0;
    i
}
fn copy_lit(d: &mut [u8], at: usize, s: &[u8]) -> usize {
    copy_into(d, at, s.as_ptr())
}
#[inline(always)]
unsafe fn lower(c: u8) -> u8 {
    // tolower((char)c): the char is sign-extended, as the C++ passes it.
    tolower(c as i8 as i32) as u8
}
unsafe fn strings() -> *mut *mut u8 {
    if SHADOW {
        addr_of_mut!(SHADOW_STRINGS.0) as *mut *mut u8
    } else {
        addr_of_mut!(localize_strings.0) as *mut *mut u8
    }
}
unsafe fn french_punct() -> *mut i32 {
    if SHADOW {
        addr_of_mut!(SHADOW_FRENCH_PUNCT)
    } else {
        addr_of_mut!(localize_french_punct)
    }
}
unsafe fn table(t: usize) -> *mut *mut Node {
    addr_of_mut!(TABLES.0[t]) as *mut *mut Node
}
unsafe fn text_base() -> *mut u8 {
    addr_of_mut!(TEXT.0) as *mut u8
}
unsafe fn invalid() -> *mut u8 {
    addr_of_mut!(INVALID) as *mut u8
}
/// localize_language_names[localize_language]; a language outside 0..2 (never set by the game) reads entry 0 here,
/// past the table in the C++.
unsafe fn language_info() -> *mut LanguageInfo {
    let l = S.language;
    let l = if (0..3).contains(&l) { l as usize } else { 0 };
    addr_of_mut!(LANGUAGE_NAMES[l])
}
/// Mempool::allocate_in_mempool: the size rounded to 16, NULL (no error) when the pool is full; unsigned arithmetic.
unsafe fn pool_alloc(pool: i32, size: u32) -> *mut u8 {
    let (buf, psize, poff) = if pool == POOL_LEVEL {
        (addr_of_mut!(LEVEL_POOL.0) as *mut u8, S.level_size, addr_of_mut!(S.level_offset))
    } else {
        (addr_of_mut!(NON_LEVEL_POOL.0) as *mut u8, S.non_level_size, addr_of_mut!(S.non_level_offset))
    };
    let size = size.wrapping_add(15) & !15;
    if (*poff).wrapping_add(size) > psize {
        return null_mut();
    }
    let p = buf.add(*poff as usize);
    *poff = (*poff).wrapping_add(size);
    p
}
/// StringPool::Add.
unsafe fn string_pool_add(s: *const u8) -> *mut u8 {
    if s.is_null() {
        return null_mut();
    }
    let len = strlen(s) as i32;
    let new_length = S.string_pool_length.wrapping_add(len).wrapping_add(1);
    let dest = (addr_of_mut!(STRING_POOL.0) as *mut u8).add(S.string_pool_length as usize);
    if new_length > STRING_POOL_SIZE as i32 {
        rs_cb_localize_string_pool_full();
        abort();
    }
    S.string_pool_length = new_length;
    strcpy(dest, s);
    S.string_pool_count += 1;
    dest
}

/// The open file of one load (TextFile on the C++ side, constructed and destroyed by the shims).
struct Tf(*mut u8);
impl Tf {
    unsafe fn open(name: *const u8) -> Tf {
        Tf(rs_cb_localize_tf_open(name))
    }
    unsafe fn close(self) {
        rs_cb_localize_tf_close(self.0)
    }
    unsafe fn rewind(&self) {
        rs_cb_localize_tf_rewind(self.0)
    }
    unsafe fn skip_to(&self, s: *const u8) -> bool {
        rs_cb_localize_tf_skip_to(self.0, s) != 0
    }
    unsafe fn skip_to_next_line(&self) {
        rs_cb_localize_tf_skip_to_next_line(self.0)
    }
    unsafe fn expect(&self, s: *const u8) {
        rs_cb_localize_tf_expect(self.0, s)
    }
    unsafe fn accept(&self, s: &[u8]) -> bool {
        rs_cb_localize_tf_accept(self.0, s.as_ptr()) != 0
    }
    unsafe fn parse_int(&self) -> i32 {
        rs_cb_localize_tf_parse_int(self.0)
    }
    unsafe fn parse_string(&self, dest: &mut [u8], open: u8, close: u8) -> i32 {
        rs_cb_localize_tf_parse_string(self.0, dest.as_mut_ptr(), dest.len() as i32, open as i8 as i32, close as i8 as i32)
    }
}

/// "#" + the language's name, lower-cased (tolower per char).
unsafe fn language_section(d: &mut [u8; 64]) {
    d[0] = b'#';
    copy_into(d, 1, addr_of!((*language_info()).name) as *const u8);
    let mut k = 0;
    while d[k] != 0 {
        d[k] = lower(d[k]);
        k += 1;
    }
}

// ---- The unit ---------------------------------------------------------------------------------------------------------

/// 0x503fe0 localize_unescape: \n \r \" \xHH (exactly two digits) in place; any other escaped character stays itself.
/// The C++ reads past the terminator after a trailing '\' or a '\x' cut short by the end; the Rust stops there (the
/// string up to the terminator is the same unless "\xH" / "\x" ends the string with a non-zero value, where the C++
/// appends the stale bytes that follow in its buffer).
#[no_mangle]
pub unsafe extern "C" fn rs_localize_unescape(text: *mut u8) {
    unescape(text)
}
unsafe fn unescape(text: *mut u8) {
    count(C_UNESCAPE);
    let t = |i: usize| text.add(i);
    let mut out = 0usize;
    let mut i = 0usize;
    while *t(i) != 0 {
        let mut c = *t(i);
        if c == b'\\' {
            i += 1;
            c = *t(i);
            if c == 0 {
                *t(out) = 0;
                out += 1;
                break;
            }
            if c == b'n' {
                c = b'\n';
            } else if c == b'r' {
                c = b'\r';
            } else if c == b'"' {
                c = b'"';
            } else if c == b'x' {
                i += 1;
                let d2 = *t(i);
                let d3 = if d2 == 0 { 0 } else { *t(i + 1) };
                let hex = [b'0', c, d2, d3, 0, 0, 0, 0];
                c = strtol(hex.as_ptr() as *const core::ffi::c_char, null_mut(), 16) as u8;
                if d2 == 0 {
                    *t(out) = c;
                    out += 1;
                    break;
                }
                i += 1;
                if d3 == 0 {
                    *t(out) = c;
                    out += 1;
                    break;
                }
            }
        }
        *t(out) = c;
        out += 1;
        i += 1;
    }
    *t(out) = 0;
}

/// 0x504070 localize_strdup: "INVALID" with no pool, the string pool for the non-level pool, else the current
/// Mempool (no NULL check in the C++, which then writes through NULL: the Rust ends the game).
#[no_mangle]
pub unsafe extern "C" fn rs_localize_strdup(text: *const u8) -> *mut u8 {
    strdup(text)
}
unsafe fn strdup(text: *const u8) -> *mut u8 {
    count(C_STRDUP);
    if S.current_pool == POOL_NONE {
        return invalid();
    }
    if S.current_pool == POOL_NON_LEVEL {
        return string_pool_add(text);
    }
    let n = strlen(text);
    let p = pool_alloc(S.current_pool, (n as u32).wrapping_add(1));
    if p.is_null() {
        abort();
    }
    strcpy(p, text);
    p
}

/// 0x5040e0 localize_table_add: the node and the copy are allocated before the duplicate test (a duplicate leaks both).
#[no_mangle]
pub unsafe extern "C" fn rs_localize_table_add(text: *const u8, english_hash: i32, table: *mut *mut Node) {
    table_add(text, english_hash, table)
}
unsafe fn table_add(text: *const u8, english_hash: i32, table: *mut *mut Node) {
    count(C_TABLE_ADD);
    if S.current_pool == POOL_NONE {
        return;
    }
    let node = pool_alloc(S.current_pool, core::mem::size_of::<Node>() as u32) as *mut Node;
    if node.is_null() {
        return;
    }
    let bucket = (english_hash as u32 % TABLE_SIZE as u32) as usize;
    (*node).text = strdup(text);
    (*node).hash = english_hash;
    (*node).next = null_mut();
    let mut p = *table.add(bucket);
    if p.is_null() {
        *table.add(bucket) = node;
        return;
    }
    if (*p).hash == english_hash && _stricmp((*p).text as *const c_char, text as *const c_char) == 0 {
        return;
    }
    while !(*p).next.is_null() {
        p = (*p).next;
        if (*p).hash == english_hash && _stricmp((*p).text as *const c_char, text as *const c_char) == 0 {
            return;
        }
    }
    (*p).next = node;
}

/// 0x504190 localize_set_string_raw (no caller). An id outside 0..999 (a write past the table in the C++) is ignored.
#[no_mangle]
pub unsafe extern "C" fn rs_localize_set_string_raw(text: *const u8, id: i32) {
    count(C_SET_STRING_RAW);
    let s = strdup(text);
    if (0..STRING_COUNT as i32).contains(&id) {
        *strings().add(id as usize) = s;
    }
}

/// 0x5041b0 localize_table_lookup: by hash only; the argument itself when not found.
#[no_mangle]
pub unsafe extern "C" fn rs_localize_table_lookup(english: *const u8, table: *mut *mut Node) -> *mut u8 {
    table_lookup(english, table)
}
unsafe fn table_lookup(english: *const u8, table: *mut *mut Node) -> *mut u8 {
    count(C_TABLE_LOOKUP);
    if english.is_null() {
        return invalid();
    }
    let h = hash(english);
    let mut p = *table.add((h as u32 % TABLE_SIZE as u32) as usize);
    while !p.is_null() {
        if (*p).hash == h {
            break;
        }
        p = (*p).next;
    }
    if p.is_null() {
        return english as *mut u8;
    }
    (*p).text
}

/// 0x504200 localize_hash: rol 6, xor the sign-extended char; -1 for NULL.
#[no_mangle]
pub unsafe extern "C" fn rs_localize_hash(text: *const u8) -> i32 {
    hash(text)
}
unsafe fn hash(text: *const u8) -> i32 {
    count(C_HASH);
    if text.is_null() {
        return -1;
    }
    let mut h: u32 = 0;
    let mut p = text;
    while *p != 0 {
        h = h.rotate_left(6) ^ (*p as i8 as i32 as u32);
        p = p.add(1);
    }
    h as i32
}

/// 0x504230 localize_load_strings: the "#<language>" section of strings.tbl, then "NULL Format String" after the last
/// id, and every unused id after it pointing at that entry.
#[no_mangle]
pub unsafe extern "C" fn rs_localize_load_strings() {
    load_strings()
}
unsafe fn load_strings() {
    count(C_LOAD_STRINGS);
    let mut section = [0u8; 64];
    language_section(&mut section);
    let tf = Tf::open(b"strings.tbl\0".as_ptr());
    tf.rewind();
    tf.skip_to(section.as_ptr());
    tf.expect(section.as_ptr());
    while !tf.accept(b"#end\0") {
        parse_string_line(tf.0);
    }
    tf.close();
    // The C++ writes into a copy too (MODERN_BUILD; the original into the literal).
    let mut null_text = *b"NULL Format String\0";
    set_string(null_text.as_mut_ptr(), S.max_string_id.wrapping_add(1));
    // The C++ reads localize_strings[max] for max outside 0..999 (past the table); the Rust leaves those slots.
    let max = S.max_string_id;
    if (0..STRING_COUNT as i32).contains(&max) {
        let st = strings();
        let mut i = max + 1;
        while i < STRING_COUNT as i32 {
            *st.add(i as usize) = *st.add(max as usize);
            i += 1;
        }
    }
}

/// 0x504400 localize_set_string: the slot and the max id are stored before the room test (a full buffer leaves the
/// id pointing at unwritten text, and NULL is returned); the buffer advances by the length before unescaping. Ids
/// 935, 936, 942 and 944 skip the font remap. An id past 999 (a write past the table in the C++) stores no slot.
#[no_mangle]
pub unsafe extern "C" fn rs_localize_set_string(text: *mut u8, id: i32) -> *mut u8 {
    set_string(text, id)
}
unsafe fn set_string(text: *mut u8, id: i32) -> *mut u8 {
    count(C_SET_STRING);
    let dest = text_base().add(S.text_used as usize);
    if id >= 0 && id < STRING_COUNT as i32 {
        *strings().add(id as usize) = dest;
    }
    let len = strlen(text) as i32;
    S.max_string_id = id;
    if len as i64 >= TEXT_SIZE as i64 + 1 - S.text_used as i64 {
        return null_mut();
    }
    unescape(text);
    match id {
        935 | 936 | 942 | 944 => {}
        _ => {
            remap_charset(text, 1);
        }
    }
    strcpy(dest, text);
    S.text_used = S.text_used.wrapping_add(len as u32).wrapping_add(1);
    dest
}

/// 0x5044d0 localize_parse_string_line: "<id>, {text}". The C++'s text buffer is uninitialised; the Rust's zeroed.
#[no_mangle]
pub unsafe extern "C" fn rs_localize_parse_string_line(tf: *mut u8) {
    parse_string_line(tf)
}
unsafe fn parse_string_line(tf: *mut u8) {
    count(C_PARSE_STRING_LINE);
    let tf = Tf(tf);
    let mut text = [0u8; 0x400];
    let id = tf.parse_int();
    tf.expect(b",\0".as_ptr());
    tf.parse_string(&mut text, b'{', b'}');
    set_string(text.as_mut_ptr(), id);
}

/// The hashes of a stack table: reads and writes outside it (past the C++'s array) read -1 / are dropped.
struct Hashes<const N: usize>([i32; N]);
impl<const N: usize> Hashes<N> {
    fn get(&self, i: i32) -> i32 {
        if i >= 0 && (i as usize) < N {
            self.0[i as usize]
        } else {
            -1
        }
    }
    fn set(&mut self, i: i32, v: i32) {
        if i >= 0 && (i as usize) < N {
            self.0[i as usize] = v;
        }
    }
}

/// 0x504520 localize_load_names: item_names.tbl (1) / quest_names.tbl (2); "#english" gives the hash per id, the
/// "#<language>" section the translation per id. Ids are not checked in the C++ (the 1000-slot stack table).
#[no_mangle]
pub unsafe extern "C" fn rs_localize_load_names(which: i32) {
    load_names(which)
}
unsafe fn load_names(which: i32) {
    count(C_LOAD_NAMES);
    let mut section = [0u8; 64];
    let mut text = [0u8; 0x200];
    let (tbl, filename): (*mut *mut Node, &[u8]) = match which {
        1 => (table(T_ITEM), b"item_names.tbl\0"),
        2 => (table(T_QUEST), b"quest_names.tbl\0"),
        _ => return,
    };
    let mut hashes = Hashes([-1i32; 1000]);
    let tf = Tf::open(filename.as_ptr());
    tf.rewind();
    tf.expect(b"#english\0".as_ptr());
    while !tf.accept(b"#End\0") {
        let id = tf.parse_int();
        tf.accept(b",\0");
        tf.parse_string(&mut text, b'"', b'"');
        unescape(text.as_mut_ptr());
        remap_charset(text.as_mut_ptr(), 1);
        hashes.set(id, hash(text.as_ptr()));
    }
    language_section(&mut section);
    tf.rewind();
    tf.skip_to(section.as_ptr());
    tf.expect(section.as_ptr());
    while !tf.accept(b"#end\0") {
        let id = tf.parse_int();
        tf.accept(b",\0");
        tf.parse_string(&mut text, b'"', b'"');
        unescape(text.as_mut_ptr());
        remap_charset(text.as_mut_ptr(), 1);
        table_add(text.as_ptr(), hashes.get(id), tbl);
    }
    tf.close();
}

/// 0x5047f0 localize_load_non_level.
#[no_mangle]
pub unsafe extern "C" fn rs_localize_load_non_level() {
    load_non_level()
}
unsafe fn load_non_level() {
    count(C_LOAD_NON_LEVEL);
    S.current_pool = POOL_NON_LEVEL;
    load_strings();
    S.strings_loaded = 1;
    load_names(1);
    S.names1_loaded = 1;
    load_names(2);
    S.names2_loaded = 1;
}

/// 0x504830 localize_add_if_missing: hashes is -1 terminated.
#[no_mangle]
pub unsafe extern "C" fn rs_localize_add_if_missing(table: *mut *mut Node, hashes: *const i32, english: *const u8, translation: *const u8) {
    count(C_ADD_IF_MISSING);
    let h = hash(english);
    let mut p = hashes;
    while *p != -1 {
        if *p == h {
            return;
        }
        p = p.add(1);
    }
    table_add(translation, h, table);
}
/// The same over the Rust's own bounded table (the C++ walks past its 500 entries when all are used).
unsafe fn add_if_missing(tbl: *mut *mut Node, hashes: &Hashes<500>, english: *const u8, translation: *const u8) {
    count(C_ADD_IF_MISSING);
    let h = hash(english);
    for &x in hashes.0.iter() {
        if x == -1 {
            break;
        }
        if x == h {
            return;
        }
    }
    table_add(translation, h, tbl);
}

/// 0x504870 localize_load_level_table: the section "<level>_dlg.tbl" / "<level>_script.tbl" of topic_names.tbl /
/// script_names.tbl; the n-th translation pairs with the n-th English line; topics drop everything from a '#'.
/// The section is lowered with the original's `i < section[i]` (the character, not the length). Names that do not
/// fit the C++'s 64-byte buffer (a stack overflow there) are cut here.
#[no_mangle]
pub unsafe extern "C" fn rs_localize_load_level_table(name: *const u8, kind: i32) {
    load_level_table(name, kind)
}
unsafe fn load_level_table(name: *const u8, kind: i32) {
    count(C_LOAD_LEVEL_TABLE);
    let mut section = [0u8; 64];
    let mut lang = [0u8; 64];
    let mut text = [0u8; 0x200];
    let mut hashes = Hashes([-1i32; 500]);
    let (filename, braces, tbl): (&[u8], bool, *mut *mut Node);
    if kind == LEVEL_TOPICS {
        filename = b"topic_names.tbl\0";
        braces = true;
        let n = copy_into(&mut section, 0, name);
        copy_lit(&mut section, n, b"_dlg.tbl\0");
        tbl = table(T_TOPIC);
    } else if kind == LEVEL_SCRIPTS {
        filename = b"script_names.tbl\0";
        tbl = table(T_SCRIPT);
        let n = copy_into(&mut section, 0, name);
        copy_lit(&mut section, n, b"_script.tbl\0");
        braces = false;
    } else {
        return;
    }
    let mut i: i32 = 0;
    while (i as usize) < section.len() && i < (section[i as usize] as i8 as i32) {
        section[i as usize] = lower(section[i as usize]);
        i += 1;
    }
    let (open, close) = if braces { (b'{', b'}') } else { (b'"', b'"') };

    let tf = Tf::open(filename.as_ptr());
    tf.rewind();
    tf.expect(b"#english\0".as_ptr());
    if tf.skip_to(section.as_ptr()) {
        tf.skip_to_next_line();
        i = 0;
        while !tf.accept(b"#Stop File\0") {
            tf.parse_int();
            tf.accept(b",\0");
            tf.parse_string(&mut text, open, close);
            unescape(text.as_mut_ptr());
            remap_charset(text.as_mut_ptr(), 1);
            hashes.set(i, hash(text.as_ptr()));
            i = i.wrapping_add(1);
        }
        language_section(&mut lang);
        tf.rewind();
        tf.skip_to(lang.as_ptr());
        tf.expect(lang.as_ptr());
        tf.skip_to(section.as_ptr());
        tf.skip_to_next_line();
        i = 0;
        while !tf.accept(b"#Stop File\0") {
            tf.parse_int();
            tf.accept(b",\0");
            tf.parse_string(&mut text, open, close);
            if kind == LEVEL_TOPICS {
                // strstr(text, "#"): cut at the first '#'.
                let mut k = 0;
                while text[k] != 0 {
                    if text[k] == b'#' {
                        text[k] = 0;
                        break;
                    }
                    k += 1;
                }
            }
            unescape(text.as_mut_ptr());
            remap_charset(text.as_mut_ptr(), 1);
            table_add(text.as_ptr(), hashes.get(i), tbl);
            i = i.wrapping_add(1);
        }
    } else if !SHADOW {
        rs_cb_localize_print_not_found(section.as_ptr(), filename.as_ptr());
    }
    tf.close();

    if kind == LEVEL_TOPICS {
        let l = S.language;
        let l = if (0..3).contains(&l) { l as usize } else { 0 };
        add_if_missing(tbl, &hashes, FAREWELL[0].as_ptr(), FAREWELL[l].as_ptr());
    } else if kind == LEVEL_SCRIPTS {
        // The party and the summons keep their names when a level's table does not list them.
        let st = strings();
        add_if_missing(tbl, &hashes, b"Joseph\0".as_ptr(), b"Joseph\0".as_ptr());
        add_if_missing(tbl, &hashes, b"Jekhar\0".as_ptr(), b"Jekhar\0".as_ptr());
        add_if_missing(tbl, &hashes, b"Flece\0".as_ptr(), b"Flece\0".as_ptr());
        add_if_missing(tbl, &hashes, b"Rosalind\0".as_ptr(), b"Rosalind\0".as_ptr());
        const SUMMONS: [(&[u8], usize); 12] = [
            (b"Golem\0", 114),
            (b"Red Minotaur\0", 116),
            (b"Blade of Urath\0", 118),
            (b"Blue Imp\0", 120),
            (b"Blackfire Elemental\0", 122),
            (b"Blood Elemental\0", 124),
            (b"Poison Elemental\0", 126),
            (b"Mist Elemental\0", 128),
            (b"Wraith\0", 130),
            (b"Jade Golem\0", 132),
            // The key is "Spirit Of Laharah" (capital O), the string-table text "Spirit of Laharah".
            (b"Spirit Of Laharah\0", 134),
            (b"Celestial Samurai\0", 136),
        ];
        for (key, id) in SUMMONS {
            add_if_missing(tbl, &hashes, key.as_ptr(), *st.add(id));
        }
    }
}

/// 0x504ed0 localize_clear_level: the level pool emptied, the topic and script tables cleared.
#[no_mangle]
pub unsafe extern "C" fn rs_localize_clear_level() {
    clear_level()
}
unsafe fn clear_level() {
    count(C_CLEAR_LEVEL);
    S.level_loading = 0;
    S.level_loaded = 0;
    S.level_offset = 0;
    *addr_of_mut!(TABLES.0[T_TOPIC]) = [null_mut(); TABLE_SIZE];
    *addr_of_mut!(TABLES.0[T_SCRIPT]) = [null_mut(); TABLE_SIZE];
}

/// 0x504f10 localize_level_init (level_load).
#[no_mangle]
pub unsafe extern "C" fn rs_localize_level_init(script_name: *const u8) {
    count(C_LEVEL_INIT);
    clear_level();
    S.current_pool = POOL_LEVEL;
    load_level_table(script_name, LEVEL_TOPICS);
    S.level_loading = 1;
    load_level_table(script_name, LEVEL_SCRIPTS);
    S.level_loaded = 1;
    S.current_pool = POOL_NONE;
}

/// 0x504f60 localize_init (LoadSettings): English; the pools set up once (Mempool::Copy); the text buffer, the string
/// pool and the non-level pool are never reset, so a second call appends (as the C++).
#[no_mangle]
pub unsafe extern "C" fn rs_localize_init() {
    count(C_INIT);
    set_language(LANGUAGE_ENGLISH);
    if S.pools_created == 0 {
        S.non_level_size = NON_LEVEL_POOL_SIZE as u32;
        S.non_level_offset = 0;
        S.level_size = LEVEL_POOL_SIZE as u32;
        S.level_offset = 0;
        S.pools_created = 1;
    }
    S.strings_loaded = 0;
    let st = strings();
    for i in 0..STRING_COUNT {
        *st.add(i) = null_mut();
    }
    *addr_of_mut!(TABLES) = Tables([[null_mut(); TABLE_SIZE]; 4]);
    S.level_loading = 0;
    S.level_loaded = 0;
    S.names1_loaded = 0;
    S.names2_loaded = 0;
    load_non_level();
}

#[no_mangle]
pub unsafe extern "C" fn rs_localize_topic_name(name: *const u8) -> *mut u8 {
    count(C_TOPIC_NAME);
    table_lookup(name, table(T_TOPIC))
}
#[no_mangle]
pub unsafe extern "C" fn rs_localize_item_name(name: *const u8) -> *mut u8 {
    count(C_ITEM_NAME);
    table_lookup(name, table(T_ITEM))
}
/// 0x505060: xor eax, eax / ret, no reference.
#[no_mangle]
pub unsafe extern "C" fn rs_localize_stub_ret0() -> i32 {
    count(C_STUB_RET0);
    0
}
#[no_mangle]
pub unsafe extern "C" fn rs_localize_quest_name(name: *const u8) -> *mut u8 {
    count(C_QUEST_NAME);
    table_lookup(name, table(T_QUEST))
}
#[no_mangle]
pub unsafe extern "C" fn rs_localize_script_name(name: *const u8) -> *mut u8 {
    count(C_SCRIPT_NAME);
    table_lookup(name, table(T_SCRIPT))
}

/// 0x5050b0 localize_set_language. The check build's instance prints nothing (the C++ instance prints).
#[no_mangle]
pub unsafe extern "C" fn rs_localize_set_language(language: i32) {
    set_language(language)
}
unsafe fn set_language(language: i32) {
    count(C_SET_LANGUAGE);
    S.language = language;
    if !SHADOW {
        rs_cb_localize_print_language(addr_of!((*language_info()).name) as *const u8);
    }
    *french_punct() = 0;
    S.is_german = 0;
    S.is_english = 0;
    match language {
        LANGUAGE_ENGLISH => S.is_english = 1,
        LANGUAGE_GERMAN => S.is_german = 1,
        LANGUAGE_FRENCH => *french_punct() = 1,
        _ => {}
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_localize_get_language_name_buf(out: *mut u8) {
    count(C_GET_LANGUAGE_NAME_BUF);
    strcpy(out, addr_of!((*language_info()).name) as *const u8);
}
#[no_mangle]
pub unsafe extern "C" fn rs_localize_get_language_code_buf(out: *mut u8) {
    count(C_GET_LANGUAGE_CODE_BUF);
    strcpy(out, addr_of!((*language_info()).code) as *const u8);
}

/// 0x5051a0 localize_remap_charset: German both ways (to_font: Windows-1252 to the font's CP437 positions), French one
/// way only (to_font ignored); English unchanged. Returns text.
#[no_mangle]
pub unsafe extern "C" fn rs_localize_remap_charset(text: *mut u8, to_font: i32) -> *mut u8 {
    remap_charset(text, to_font)
}
unsafe fn remap_charset(text: *mut u8, to_font: i32) -> *mut u8 {
    count(C_REMAP_CHARSET);
    let mut i = 0usize;
    match S.language {
        LANGUAGE_FRENCH => {
            while *text.add(i) != 0 {
                let c = text.add(i);
                *c = match *c {
                    0xe1 => 0xa0,
                    0xe0 => 0x85,
                    0xe2 => 0x83,
                    0xe5 => 0x86,
                    0xc5 => 0x8f,
                    0xeb => 0x89,
                    0xea => 0x88,
                    0xc9 | 0xe9 => 0x82,
                    0xc8 | 0xe8 => 0x8a,
                    0xc4 => 0x90,
                    0xef => 0x8b,
                    0xee => 0x8c,
                    0xf2 => 0x95,
                    0xf3 => 0xa2,
                    0xf4 => 0x93,
                    0xfa => 0xa3,
                    0xf9 => 0x97,
                    0xfb => 0x96,
                    0xc0 | 0xc1 | 0xc2 | 0xca | 0xce | 0xcf | 0xd9 | 0xda | 0xdb => 0xff,
                    0xe7 => 0x87,
                    0xc7 => 0x80,
                    0xe6 => 0x91,
                    0xc6 => 0x92,
                    0x9c => 0x9b,
                    0x8c => 0x9c,
                    x => x,
                };
                i += 1;
            }
            text
        }
        LANGUAGE_GERMAN => {
            if to_font == 0 {
                while *text.add(i) != 0 {
                    let c = text.add(i);
                    *c = match *c {
                        0x81 => 0xfc,
                        0x84 => 0xe4,
                        0x94 => 0xf6,
                        0x9a => 0xdc,
                        0x8e => 0xc4,
                        0x99 => 0xd6,
                        0xe1 => 0xdf,
                        x => x,
                    };
                    i += 1;
                }
            } else {
                while *text.add(i) != 0 {
                    let c = text.add(i);
                    *c = match *c {
                        0xfc => 0x81,
                        0xe4 => 0x84,
                        0xf6 => 0x94,
                        0xdc => 0x9a,
                        0xc4 => 0x8e,
                        0xd6 => 0x99,
                        0xdf => 0xbc,
                        x => x,
                    };
                    i += 1;
                }
            }
            text
        }
        _ => text,
    }
}

/// 0x5054e0 localize_get_string_ptr (no caller): the slot of this instance's table.
#[no_mangle]
pub unsafe extern "C" fn rs_localize_get_string_ptr(id: i32) -> *mut *mut u8 {
    count(C_GET_STRING_PTR);
    strings().offset(id as isize)
}
/// 0x5054f0 localize_string_or_invalid: *p, or "INVALID".
#[no_mangle]
pub unsafe extern "C" fn rs_localize_string_or_invalid(p: *mut *mut u8) -> *mut u8 {
    count(C_STRING_OR_INVALID);
    if !p.is_null() && !(*p).is_null() {
        return *p;
    }
    invalid()
}
#[no_mangle]
pub unsafe extern "C" fn rs_localize_get_language_name() -> *mut u8 {
    count(C_GET_LANGUAGE_NAME);
    addr_of_mut!((*language_info()).name) as *mut u8
}

// ---- For the glue (check mode, the dump) and the difftest -------------------------------------------------------------

/// Check build: this instance uses the private shadow table and flag and prints nothing (set before its first call).
#[no_mangle]
pub unsafe extern "C" fn rs_localize_set_shadow(on: i32) {
    SHADOW = on != 0;
}
/// This instance's string table (the public one, or the shadow in the check build).
#[no_mangle]
pub unsafe extern "C" fn rs_localize_strings_table() -> *mut *mut u8 {
    strings()
}
/// This instance's localize_french_punct.
#[no_mangle]
pub unsafe extern "C" fn rs_localize_french_punct_value() -> i32 {
    *french_punct()
}
/// A table: 0 topic, 1 script, 2 quest, 3 item.
#[no_mangle]
pub unsafe extern "C" fn rs_localize_table(t: i32) -> *mut *mut Node {
    if (0..4).contains(&t) {
        table(t as usize)
    } else {
        null_mut()
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_localize_state() -> *const State {
    addr_of!(S)
}
/// The text buffer (the slot offsets the glue compares are relative to it).
#[no_mangle]
pub unsafe extern "C" fn rs_localize_text_base() -> *const u8 {
    text_base()
}
/// The difftest only: back to the start-up state (buffers emptied, pools as before localize_init's first Copy).
#[no_mangle]
pub unsafe extern "C" fn rs_localize_reset_for_test() {
    *addr_of_mut!(S) = State {
        language: 0,
        is_german: 0,
        is_english: 1,
        pools_created: 0,
        strings_loaded: 0,
        level_loading: 0,
        names1_loaded: 0,
        names2_loaded: 0,
        level_loaded: 0,
        max_string_id: 0,
        current_pool: 0,
        text_used: 0,
        string_pool_length: 0,
        string_pool_count: 0,
        non_level_size: 0,
        non_level_offset: 0,
        level_size: 0,
        level_offset: 0,
    };
    *addr_of_mut!(TABLES) = Tables([[null_mut(); TABLE_SIZE]; 4]);
    let st = strings();
    for i in 0..STRING_COUNT {
        *st.add(i) = null_mut();
    }
    *french_punct() = 0;
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::ptr::null;
    // The pure parts that call nothing outside (hash and the remap; unescape calls the CRT's strtol only for \x).
    #[test]
    fn hash_matches_the_rol6_xor() {
        unsafe {
            assert_eq!(hash(null()), -1);
            assert_eq!(hash(b"\0".as_ptr()), 0);
            // 'A' = 0x41; then rol6(0x41) ^ 'B' = 0x1040 ^ 0x42.
            assert_eq!(hash(b"AB\0".as_ptr()), 0x1040 ^ 0x42);
            // A high byte is sign-extended: 0xe9 -> 0xffffffe9.
            assert_eq!(hash(b"\xe9\0".as_ptr()), 0xffffffe9u32 as i32);
        }
    }
    #[test]
    fn remap_german_and_french() {
        unsafe {
            let saved = S.language;
            S.language = LANGUAGE_GERMAN;
            let mut t = *b"\xfc\xdf\xe1a\0";
            remap_charset(t.as_mut_ptr(), 1);
            assert_eq!(&t, b"\x81\xbc\xe1a\0");
            remap_charset(t.as_mut_ptr(), 0);
            assert_eq!(&t, b"\xfc\xbc\xdfa\0");
            S.language = LANGUAGE_FRENCH;
            let mut f = *b"\x8c\x9c\xc4\xdb\0";
            remap_charset(f.as_mut_ptr(), 0);
            assert_eq!(&f, b"\x9c\x9b\x90\xff\0");
            S.language = saved;
        }
    }
}

/// cargo test: stand-ins for the glue's shims (the tests above open no file and print nothing).
#[cfg(test)]
mod test_env {
    #[no_mangle]
    extern "C" fn rs_cb_localize_tf_open(_name: *const u8) -> *mut u8 {
        core::ptr::null_mut()
    }
    #[no_mangle]
    extern "C" fn rs_cb_localize_tf_close(_tf: *mut u8) {}
    #[no_mangle]
    extern "C" fn rs_cb_localize_tf_rewind(_tf: *mut u8) {}
    #[no_mangle]
    extern "C" fn rs_cb_localize_tf_skip_to(_tf: *mut u8, _s: *const u8) -> i32 {
        0
    }
    #[no_mangle]
    extern "C" fn rs_cb_localize_tf_skip_to_next_line(_tf: *mut u8) {}
    #[no_mangle]
    extern "C" fn rs_cb_localize_tf_expect(_tf: *mut u8, _s: *const u8) {}
    #[no_mangle]
    extern "C" fn rs_cb_localize_tf_accept(_tf: *mut u8, _s: *const u8) -> i32 {
        1
    }
    #[no_mangle]
    extern "C" fn rs_cb_localize_tf_parse_int(_tf: *mut u8) -> i32 {
        0
    }
    #[no_mangle]
    extern "C" fn rs_cb_localize_tf_parse_string(_tf: *mut u8, d: *mut u8, _size: i32, _o: i32, _c: i32) -> i32 {
        unsafe { *d = 0 };
        0
    }
    #[no_mangle]
    extern "C" fn rs_cb_localize_print_language(_name: *const u8) {}
    #[no_mangle]
    extern "C" fn rs_cb_localize_print_not_found(_s: *const u8, _f: *const u8) {}
    #[no_mangle]
    extern "C" fn rs_cb_localize_string_pool_full() {}
}
