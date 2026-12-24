//! Round 5 of the parallel Rust port (2026-12-15; src/rust/notes/parse_strings.md): the table parser
//! (vsdk/parse.cpp, class TextFile and the to-text helpers), the vsdk String class and TextBuffer
//! (vsdk/unnamed_string_0x5566e0.cpp) and the plain C string helpers (vsdk/plainstring.cpp), as the 64-bit
//! experimental build compiles them (`FIXED_BUILD`, `EXPERIMENTAL_BUILD`, `MODERN_BUILD`: D27231 and D27232 of the
//! pre-port check included).
//!
//! The data stays C++'s (the String and TextFile objects belong to their callers; `wide_charmap_table` and the
//! `file_blast_*` globals are C++ globals). Every allocation and free goes through the C++ (`new char[n]`, `delete`),
//! so the game's operator new (the current mempool, else malloc) does the work as before. The C library calls the
//! C++ makes (strlen, strcpy, strncpy, strstr, strchr, _strnicmp, _stricmp, tolower, toupper, atof, sprintf, printf)
//! are the same calls here: their exact behaviour (overlapping strcpy, strncpy's padding, the CRT's tolower) is part
//! of the result. The control flow, the cursor and line arithmetic and the index loops are the Rust's.
//!
//! The original's out-of-range reads and writes are kept as raw pointer accesses where the C++ makes them (no index
//! check turns a C++ overrun into a different behaviour) and counted in the event slots after the functions.
//! `TextFile::Error` never returns: it calls `DebugError` (a message box, then exit) in a loop, as `VSDK_ERROR` does.

// The cargo test build of the crate links no C++: the module is left out of it (the difftest builds it alone).
#![cfg(not(test))]

use core::ffi::{c_char, c_int, c_void};
use core::ptr::{null, null_mut};

// ---- The function table (engine/rust/parse_strings_rust.h, the same order) ------------------------------------------

pub const F_IS_BLANK: usize = 0;
pub const F_TRIM_LEADING_WHITESPACE: usize = 1;
pub const F_TRIM_TRAILING_WHITESPACE: usize = 2;
pub const F_TRIM_WHITESPACE: usize = 3;
pub const F_INT_TO_STRING_WITH_COMMAS: usize = 4;
pub const F_GR_STRING_TRUNCATE_ELLIPSIS: usize = 5;
pub const F_STRCAT_CHAR: usize = 6;
pub const F_STRISTR: usize = 7;
pub const F_STRLWR: usize = 8;
pub const F_STRUPR: usize = 9;
pub const F_INT_TO_STRING: usize = 10;
pub const F_INT_TO_HEX_STRING: usize = 11;
pub const F_FLOAT_TO_STRING: usize = 12;
pub const F_BYTE_COUNT_TO_STRING: usize = 13;
pub const F_VECTOR3_TO_STRING_BUF: usize = 14;
pub const F_PTR_TO_HEX_STRING: usize = 15;
pub const F_STRING_TO_WIDE_CHARMAP: usize = 16;
pub const F_WIDE_CHARMAP_TO_STRING: usize = 17;
pub const F_S_ASSIGN_N: usize = 18;
pub const F_S_ASSIGN_CHAR: usize = 19;
pub const F_S_ALLOC: usize = 20;
pub const F_S_FREE: usize = 21;
pub const F_S_C_STR: usize = 22;
pub const F_S_SIZE: usize = 23;
pub const F_S_EMPTY: usize = 24;
pub const F_S_IS_BLANK: usize = 25;
pub const F_S_TO_LOWER: usize = 26;
pub const F_S_TO_UPPER: usize = 27;
pub const F_S_FIND_NOCASE: usize = 28;
pub const F_S_TRIM_LEFT: usize = 29;
pub const F_S_TRIM_RIGHT: usize = 30;
pub const F_S_TO_FLOAT: usize = 31;
pub const F_S_TRIM: usize = 32;
pub const F_S_CLEAR_THUNK: usize = 33;
pub const F_S_ASSIGN_STRING: usize = 34;
pub const F_S_ASSIGN_CSTR: usize = 35;
pub const F_S_ASSIGN_CHAR_OP: usize = 36;
pub const F_S_INDEX: usize = 37;
pub const F_CMP0: usize = 38; // 18 comparisons: eq, ne, lt, gt, le, ge, each (S,S), (c,S), (S,c)
pub const F_TB_CLEAR: usize = 56;
pub const F_TB_GET_TEXT: usize = 57;
pub const F_TB_GET_LENGTH: usize = 58;
pub const F_TB_APPEND: usize = 59;
pub const F_SKIP_BLOCK_COMMENT: usize = 60;
pub const F_SKIP_SPACES: usize = 61;
pub const F_SKIP_WHITESPACE: usize = 62;
pub const F_SKIP_TO_NEXT_LINE: usize = 63;
pub const F_SKIP_TO_WRAP: usize = 64;
pub const F_SKIP_TO: usize = 65;
pub const F_SKIP_PAST_WRAP: usize = 66;
pub const F_SKIP_PAST: usize = 67;
pub const F_COPY_UNTIL: usize = 68;
pub const F_GET_POSITION: usize = 69;
pub const F_SET_POSITION: usize = 70;
pub const F_CLOSE: usize = 71;
pub const F_REWIND: usize = 72;
pub const F_ERROR: usize = 73;
pub const F_SKIP_LINE: usize = 74;
pub const F_READ_LINE: usize = 75;
pub const F_SKIP_WHITESPACE_AND_LINE: usize = 76;
pub const F_READ_NEXT_LINE: usize = 77;
pub const F_PEEK: usize = 78;
pub const F_ACCEPT: usize = 79;
pub const F_ACCEPT_QUOTED: usize = 80;
pub const F_EXPECT: usize = 81;
pub const F_PARSE_BOOL: usize = 82;
pub const F_PARSE_INT: usize = 83;
pub const F_PARSE_UINT: usize = 84;
pub const F_PARSE_FLOAT: usize = 85;
pub const F_PARSE_VECTOR: usize = 86;
pub const F_PARSE_MATRIX: usize = 87;
pub const F_PARSE_DELIMITED_STRING: usize = 88;
pub const F_PARSE_STRING: usize = 89;
pub const F_PARSE_MULTILINE: usize = 90;
pub const F_PARSE_MULTILINE_JOINED: usize = 91;
pub const F_PARSE_STRING_LIST: usize = 92;
pub const F_PARSE_INT_LIST: usize = 93;
pub const F_PARSE_FLOAT_LIST: usize = 94;
pub const F_PARSE_FLAGS: usize = 95;
pub const F_PARSE_TYPE_STRING: usize = 96;
pub const F_BOOL_TO_CSTR: usize = 97;
pub const F_VECTOR3_TO_CSTR: usize = 98;
pub const F_MATRIX3_TO_CSTR: usize = 99;
pub const F_FILE_WRITE_TEXT_BLOCK: usize = 100;
pub const F_AT_END: usize = 101;
pub const F_FILE_BLAST_INTO_BUFFER: usize = 102;
pub const F_COUNT: usize = 103;
// Events (counted by the Rust only).
pub const EV_ERROR_PAST_END: usize = 103;
pub const EV_HEX_NUL: usize = 104;
pub const EV_MULTILINE_BEFORE: usize = 105;
pub const EV_LIST_OVER_MAX: usize = 106;
pub const EV_STRISTR_LONG: usize = 107;
pub const EV_WIDE_UNWRITTEN: usize = 108;
pub const EV_EMPTY_NULL: usize = 109;
pub const EV_TB_DROP_PAST: usize = 110;
pub const C_COUNT: usize = 111;

rs_counters!(rs_parse_strings_counters, ParseStringsCounters, C_COUNT);

// ---- The C++ layouts (64-bit build; the glue asserts the same sizes and offsets) ------------------------------------

/// vsdk/os/vstring.h String: max_len +0, buf +8.
#[repr(C)]
pub struct PsString {
    pub max_len: i32,
    pub buf: *mut c_char,
}
/// vsdk/parse/parse.h TextFile.
#[repr(C)]
pub struct TextFile {
    pub buffer: *mut c_char,
    pub cursor: *mut c_char,
    pub filename: [c_char; 0x40],
    pub line: i32,
    pub size: i32,
}
/// TextFilePosition {line, cursor}.
#[repr(C)]
pub struct TextFilePosition {
    pub line: i32,
    pub cursor: *mut c_char,
}
/// vsdk/os/vstring.h TextBuffer.
#[repr(C)]
pub struct TextBuffer {
    pub buf: *mut c_char,
    pub external: bool,
    pub size: i32,
    pub length: i32,
    pub max_lines: i32,
    pub num_lines: i32,
}
#[repr(C)]
pub struct Vector3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
#[repr(C)]
pub struct Matrix {
    pub rvec: Vector3,
    pub uvec: Vector3,
    pub fvec: Vector3,
}
const _: () = assert!(core::mem::size_of::<PsString>() == 16);
const _: () = assert!(core::mem::size_of::<TextFile>() == 0x58 && core::mem::offset_of!(TextFile, line) == 0x50);
const _: () = assert!(core::mem::size_of::<TextFilePosition>() == 16 && core::mem::offset_of!(TextFilePosition, cursor) == 8);
const _: () = assert!(core::mem::size_of::<TextBuffer>() == 0x20 && core::mem::offset_of!(TextBuffer, size) == 0xc);
const _: () = assert!(core::mem::size_of::<Matrix>() == 36);

pub type IntLookup = Option<unsafe extern "C" fn(*mut i32, i32, *const c_char) -> bool>;

#[allow(improper_ctypes)]
extern "C" {
    fn strlen(s: *const c_char) -> usize;
    fn strcpy(d: *mut c_char, s: *const c_char) -> *mut c_char;
    fn strcat(d: *mut c_char, s: *const c_char) -> *mut c_char;
    fn strncpy(d: *mut c_char, s: *const c_char, n: usize) -> *mut c_char;
    fn strstr(s: *const c_char, t: *const c_char) -> *mut c_char;
    fn strchr(s: *const c_char, c: c_int) -> *mut c_char;
    fn _strnicmp(a: *const c_char, b: *const c_char, n: usize) -> c_int;
    fn _stricmp(a: *const c_char, b: *const c_char) -> c_int;
    fn tolower(c: c_int) -> c_int;
    fn toupper(c: c_int) -> c_int;

    // modern/rust_parse_strings.cpp (the difftest has its own).
    fn parse_strings_new_chars(n: c_int) -> *mut c_char;
    fn parse_strings_delete(p: *mut c_void);
    #[cfg_attr(feature = "retired_parse_strings", link_name = "rs_mem_time_DebugError")] fn parse_strings_debug_error(file: *const c_char, line: c_int, msg: *const c_char);
    #[cfg_attr(feature = "retired_parse_strings", link_name = "rs_gr2d_get_string_size")] fn parse_strings_gr_get_string_size(w: *mut c_int, h: *mut c_int, s: *const c_char, len: c_int, font: c_int);
    #[cfg_attr(feature = "retired_parse_strings", link_name = "rs_vfile_File_write_line")] fn parse_strings_file_write_line(f: *mut c_void, text: *const c_char, len: c_int);
    #[cfg_attr(feature = "retired_parse_strings", link_name = "rs_files_packfile_read_whole_file")] fn parse_strings_packfile_read_whole_file(buf: *mut c_char, size: c_int, name: *const c_char) -> c_int;
    #[cfg_attr(feature = "retired_parse_strings", link_name = "rs_allocators_deallocate_from_commonblock")] fn parse_strings_deallocate_from_commonblock(p: *mut c_void);

    // C++ globals (plainstring.cpp, parse.cpp).
    static wide_charmap_table: [u16; 86];
    static mut file_blast_size: c_int;
    static mut file_blast_buffer: *mut c_char;
    static mut file_blast_filename: [c_char; 0x30];
}
use crate::glue::cfmt::{atof, printf, sprintf};

const PARSE_CPP: *const c_char = c"D:\\projects\\Summoner\\pccode\\vsdk\\parse\\parse.cpp".as_ptr();
const HEX_DIGITS: *const c_char = c"0123456789abcdefABCDEF".as_ptr();

// ---- Small things ---------------------------------------------------------------------------------------------------

#[inline(always)]
unsafe fn at(p: *const c_char, i: isize) -> i8 {
    *p.offset(i) as i8
}
#[inline(always)]
unsafe fn cur(t: *mut TextFile) -> i8 {
    *(*t).cursor as i8
}
#[inline(always)]
unsafe fn adv(t: *mut TextFile, n: isize) {
    (*t).cursor = (*t).cursor.wrapping_offset(n);
}
#[inline(always)]
fn ws3(c: i8) -> bool {
    c == b' ' as i8 || c == b'\t' as i8 || c == b'\n' as i8
}
#[inline(always)]
unsafe fn slen(s: *const c_char) -> i32 {
    strlen(s) as i32
}
const CH_CR: i8 = b'\r' as i8;
const CH_LF: i8 = b'\n' as i8;

/// Error() never returns: VSDK_ERROR is `for (;;) DebugError(file, line, msg)`.
unsafe fn vsdk_error(line: c_int, msg: *const c_char) -> ! {
    loop {
        parse_strings_debug_error(PARSE_CPP, line, msg);
    }
}

// ---- plainstring.cpp ------------------------------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_is_blank(s: *const c_char) -> bool {
    count(F_IS_BLANK);
    let len = slen(s);
    if len <= 0 {
        return true;
    }
    for i in 0..len as isize {
        if !ws3(at(s, i)) {
            return false;
        }
    }
    true
}

#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_trim_leading_whitespace(dest: *mut c_char, src: *const c_char) {
    count(F_TRIM_LEADING_WHITESPACE);
    let len = slen(src);
    let mut i = 0;
    while i < len {
        if !ws3(at(src, i as isize)) {
            break;
        }
        i += 1;
    }
    strcpy(dest, src.offset(i as isize));
}

#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_trim_trailing_whitespace(dest: *mut c_char, src: *const c_char) {
    count(F_TRIM_TRAILING_WHITESPACE);
    let mut i = slen(src) - 1;
    while i >= 0 {
        if !ws3(at(src, i as isize)) {
            break;
        }
        i -= 1;
    }
    strncpy(dest, src, (i + 1) as usize);
    *dest.offset((i + 1) as isize) = 0;
}

#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_trim_whitespace(dest: *mut c_char, src: *const c_char, _max_length: c_int) {
    count(F_TRIM_WHITESPACE);
    let mut first = 0;
    let len = slen(src);
    while first < len {
        if !ws3(at(src, first as isize)) {
            break;
        }
        first += 1;
    }
    let mut last = len - 1;
    while last >= 0 {
        if !ws3(at(src, last as isize)) {
            break;
        }
        last -= 1;
    }
    let n = last - first + 1;
    if n <= 0 {
        *dest = 0;
        return;
    }
    strncpy(dest, src.offset(first as isize), n as usize);
    *dest.offset(n as isize) = 0;
}

#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_int_to_string_with_commas(dest: *mut c_char, size: c_int, value: c_int) -> *mut c_char {
    count(F_INT_TO_STRING_WITH_COMMAS);
    let mut buf = [0 as c_char; 32];
    let b = buf.as_mut_ptr();
    sprintf!(b, c"%d".as_ptr(), value);
    let len = slen(b);
    let neg = (value < 0) as i32;
    let commas = (len - neg - 1) / 3;
    if len + commas >= size {
        return null_mut();
    }
    if commas == 0 {
        strcpy(dest, b);
        return dest;
    }
    let mut first = (len - neg) % 3 + (neg != 0) as i32;
    if first == 0 {
        first = 3;
    }
    strncpy(dest, b, first as usize);
    let mut pos = first;
    while first < len {
        *dest.offset(pos as isize) = b',' as c_char;
        pos += 1;
        strncpy(dest.offset(pos as isize), b.offset(first as isize), 3);
        first += 3;
        pos += 3;
    }
    *dest.offset(pos as isize) = 0;
    dest
}

#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_gr_string_truncate_ellipsis(dest: *mut c_char, s: *const c_char, max_w: c_int, font: c_int) -> *mut c_char {
    count(F_GR_STRING_TRUNCATE_ELLIPSIS);
    let (mut w, mut h) = (0, 0);
    let mut buf = [0 as c_char; 256];
    let b = buf.as_mut_ptr();
    strcpy(b, s);
    parse_strings_gr_get_string_size(&mut w, &mut h, b, font, -1);
    if w > max_w {
        strcat(b, c"...".as_ptr());
        parse_strings_gr_get_string_size(&mut w, &mut h, b, font, -1);
        while w > max_w {
            *b.wrapping_add(strlen(b).wrapping_sub(4)) = b'.' as c_char;
            *b.wrapping_add(strlen(b).wrapping_sub(1)) = 0;
            parse_strings_gr_get_string_size(&mut w, &mut h, b, -1, -1);
        }
    }
    strcpy(dest, b);
    dest
}

#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_strcat_char(string: *mut c_char, c: c_char) -> *mut c_char {
    count(F_STRCAT_CHAR);
    let len = slen(string) as isize;
    *string.offset(len) = c;
    *string.offset(len + 1) = 0;
    string
}

#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_stristr(str: *const c_char, substr: *const c_char) -> *mut c_char {
    count(F_STRISTR);
    let mut lstr = [0 as c_char; 512];
    let mut lsub = [0 as c_char; 512];
    let (ls, lb) = (lstr.as_mut_ptr(), lsub.as_mut_ptr());
    let len = slen(str);
    let sublen = slen(substr);
    if len >= 512 || sublen >= 512 {
        count(EV_STRISTR_LONG);
    }
    // The C++ writes past its 512-byte copies for longer strings; so does this (the same raw writes).
    let mut i = 0;
    while i < len {
        *ls.wrapping_offset(i as isize) = tolower(at(str, i as isize) as c_int) as c_char;
        i += 1;
    }
    *ls.wrapping_offset(i as isize) = 0;
    i = 0;
    while i < sublen {
        *lb.wrapping_offset(i as isize) = tolower(at(substr, i as isize) as c_int) as c_char;
        i += 1;
    }
    *lb.wrapping_offset(i as isize) = 0;
    let p = strstr(ls, lb);
    if p.is_null() {
        return null_mut();
    }
    (str as *mut c_char).wrapping_offset(p.offset_from(ls))
}

#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_strlwr(s: *mut c_char) -> *mut c_char {
    count(F_STRLWR);
    let len = slen(s);
    for i in 0..len.max(0) as isize {
        *s.offset(i) = tolower(at(s, i) as c_int) as c_char;
    }
    s
}

#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_strupr(s: *mut c_char) -> *mut c_char {
    count(F_STRUPR);
    let len = slen(s);
    for i in 0..len.max(0) as isize {
        *s.offset(i) = toupper(at(s, i) as c_int) as c_char;
    }
    s
}

#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_int_to_string(dest: *mut c_char, _size: c_int, value: c_int) -> *mut c_char {
    count(F_INT_TO_STRING);
    let mut buf = [0 as c_char; 32];
    sprintf!(buf.as_mut_ptr(), c"%d".as_ptr(), value);
    strcpy(dest, buf.as_ptr());
    dest
}

#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_int_to_hex_string(dest: *mut c_char, _size: c_int, value: c_int) -> *mut c_char {
    count(F_INT_TO_HEX_STRING);
    let mut buf = [0 as c_char; 32];
    sprintf!(buf.as_mut_ptr(), c"0x%x".as_ptr(), value);
    strcpy(dest, buf.as_ptr());
    dest
}

#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_float_to_string(dest: *mut c_char, _size: c_int, value: f32, precision: c_int) -> *mut c_char {
    count(F_FLOAT_TO_STRING);
    let mut buf = [0 as c_char; 32];
    sprintf!(buf.as_mut_ptr(), c"%.*f".as_ptr(), precision, value as f64);
    strcpy(dest, buf.as_ptr());
    dest
}

#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_byte_count_to_string(dest: *mut c_char, _size: c_int, bytes: c_int) -> *mut c_char {
    count(F_BYTE_COUNT_TO_STRING);
    let mut buf = [0 as c_char; 64];
    let b = buf.as_mut_ptr();
    if bytes < 999 {
        sprintf!(b, c"%d bytes".as_ptr(), bytes);
    } else {
        // D27232: the unrounded kB value (a double in the 64-bit build, the x87 register in the original).
        let kb: f64 = bytes as f64 / 1024.0;
        if kb < 999.99f32 as f64 {
            sprintf!(b, c"%.2f KB".as_ptr(), kb);
        } else {
            sprintf!(b, c"%.2f MB".as_ptr(), kb / 1024.0);
        }
    }
    strcpy(dest, b);
    dest
}

#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_vector3_to_string_buf(dest: *mut c_char, _size: c_int, v: *const Vector3, precision: c_int) -> *mut c_char {
    count(F_VECTOR3_TO_STRING_BUF);
    let mut buf = [0 as c_char; 256];
    sprintf!(buf.as_mut_ptr(), c"< %.*f, %.*f, %.*f >".as_ptr(), precision, (*v).x as f64, precision, (*v).y as f64, precision,
        (*v).z as f64);
    strcpy(dest, buf.as_ptr());
    dest
}

#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_ptr_to_hex_string(dest: *mut c_char, _size: c_int, value: *const c_void) -> *mut c_char {
    count(F_PTR_TO_HEX_STRING);
    let mut buf = [0 as c_char; 32];
    // (unsigned int)value: the low 32 bits of the pointer in the 64-bit build.
    sprintf!(buf.as_mut_ptr(), c"0x%x".as_ptr(), value as usize as u32);
    strcpy(dest, buf.as_ptr());
    dest
}

#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_string_to_wide_charmap(dest: *mut u16, src: *const c_char) {
    count(F_STRING_TO_WIDE_CHARMAP);
    let mut i: isize = 0;
    loop {
        let mut c = at(src, i) as i32;
        if c as i8 == 0 {
            break;
        }
        c -= 0x20;
        if c < 0 || c >= 86 {
            break;
        }
        *dest.offset(i) = wide_charmap_table[c as usize];
        i += 1;
    }
    *dest.offset(i) = 0;
}

#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_wide_charmap_to_string(dest: *mut c_char, mut src: *const u16) {
    count(F_WIDE_CHARMAP_TO_STRING);
    let mut i: isize = 0;
    loop {
        if *src == 0 {
            break;
        }
        let mut found = false;
        for j in 0..86usize {
            if *src == wide_charmap_table[j] {
                *dest.offset(i) = (j as i32 + 0x20) as c_char;
                found = true;
                break;
            }
        }
        if !found {
            count(EV_WIDE_UNWRITTEN);
        }
        i += 1;
        src = src.add(1);
    }
    *dest.offset(i) = 0;
}

// ---- String (unnamed_string_0x5566e0.cpp) ---------------------------------------------------------------------------

unsafe fn s_free(t: *mut PsString) {
    if !(*t).buf.is_null() {
        parse_strings_delete((*t).buf as *mut c_void);
        (*t).buf = null_mut();
    }
}
unsafe fn s_assign_n(t: *mut PsString, s: *const c_char, n: i32) {
    s_free(t);
    (*t).max_len = if !s.is_null() { slen(s) } else { 0 };
    if n >= 0 && n < (*t).max_len {
        (*t).max_len = n;
    }
    if (*t).max_len != 0 {
        let m = (*t).max_len;
        (*t).buf = parse_strings_new_chars(m + 1);
        strncpy((*t).buf, s, m as usize);
        *(*t).buf.offset(m as isize) = 0;
    } else {
        (*t).max_len = 0;
        (*t).buf = null_mut();
    }
}
unsafe fn s_assign_char(t: *mut PsString, c: c_char) {
    s_free(t);
    (*t).max_len = 1;
    let p = parse_strings_new_chars(2);
    (*t).buf = p;
    *p = c;
    *p.add(1) = 0;
}
unsafe fn s_empty(t: *const PsString) -> bool {
    if (*t).max_len <= 0 {
        return true;
    }
    if (*t).buf.is_null() {
        count(EV_EMPTY_NULL);
    }
    // The C++ reads through a NULL buf here (after trim_left / trim_right freed an all-blank string): so does this.
    core::ptr::read_volatile((*t).buf) == 0
}
unsafe fn s_trim_left(t: *mut PsString) {
    if (*t).buf.is_null() {
        return;
    }
    let mut i = 0;
    while i < (*t).max_len {
        if !ws3(at((*t).buf, i as isize)) {
            break;
        }
        i += 1;
    }
    if i == (*t).max_len {
        s_free(t);
        return;
    }
    if i > 0 {
        strcpy((*t).buf, (*t).buf.offset(i as isize));
    }
}
unsafe fn s_trim_right(t: *mut PsString) {
    if (*t).buf.is_null() {
        return;
    }
    let mut i = (*t).max_len - 1;
    while i >= 0 {
        if !ws3(at((*t).buf, i as isize)) {
            break;
        }
        i -= 1;
    }
    if i >= 0 {
        *(*t).buf.offset((i + 1) as isize) = 0;
    } else {
        s_free(t);
    }
}
unsafe fn s_assign_cstr(t: *mut PsString, s: *const c_char) -> *mut PsString {
    if s.is_null() {
        s_free(t);
        s_assign_n(t, c"".as_ptr(), -1);
        return t;
    }
    if s != (*t).buf as *const c_char {
        if slen(s) == (*t).max_len {
            if !(*t).buf.is_null() {
                strcpy((*t).buf, s);
            }
        } else {
            s_free(t);
            s_assign_n(t, s, -1);
        }
    }
    t
}
static mut INDEX_NONE: c_char = 0;
unsafe fn s_index(t: *mut PsString, n: i32) -> *mut c_char {
    if n >= 0 && n < (*t).max_len {
        return (*t).buf.offset(n as isize);
    }
    let p = core::ptr::addr_of_mut!(INDEX_NONE);
    *p = 0;
    p
}

#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_String_assign_n(t: *mut PsString, s: *const c_char, n: c_int) {
    count(F_S_ASSIGN_N);
    s_assign_n(t, s, n);
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_String_assign_char(t: *mut PsString, c: c_char) {
    count(F_S_ASSIGN_CHAR);
    s_assign_char(t, c);
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_String_alloc(t: *mut PsString, len: c_int) {
    count(F_S_ALLOC);
    s_free(t);
    (*t).max_len = len;
    if len != 0 {
        (*t).buf = parse_strings_new_chars(len + 1);
        *(*t).buf = 0;
    } else {
        (*t).buf = null_mut();
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_String_free(t: *mut PsString) {
    count(F_S_FREE);
    s_free(t);
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_String_c_str(t: *const PsString) -> *const c_char {
    count(F_S_C_STR);
    if (*t).buf.is_null() {
        return c"".as_ptr();
    }
    (*t).buf
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_String_size(t: *const PsString) -> c_int {
    count(F_S_SIZE);
    if !(*t).buf.is_null() {
        return slen((*t).buf);
    }
    0
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_String_empty(t: *const PsString) -> bool {
    count(F_S_EMPTY);
    s_empty(t)
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_String_is_blank(t: *const PsString) -> bool {
    count(F_S_IS_BLANK);
    if s_empty(t) {
        return true;
    }
    for i in 0..(*t).max_len as isize {
        if !ws3(at((*t).buf, i)) {
            return false;
        }
    }
    true
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_String_to_lower(t: *mut PsString) {
    count(F_S_TO_LOWER);
    for i in 0..(*t).max_len.max(0) as isize {
        *(*t).buf.offset(i) = tolower(at((*t).buf, i) as c_int) as c_char;
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_String_to_upper(t: *mut PsString) {
    count(F_S_TO_UPPER);
    for i in 0..(*t).max_len.max(0) as isize {
        *(*t).buf.offset(i) = toupper(at((*t).buf, i) as c_int) as c_char;
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_String_find_nocase(t: *const PsString, s: *const c_char, from_end: bool) -> c_int {
    count(F_S_FIND_NOCASE);
    if s.is_null() {
        return 0;
    }
    let len = slen(s);
    if len == 0 {
        return 0;
    }
    if from_end {
        let mut i = (*t).max_len;
        loop {
            let old = i;
            i = i.wrapping_sub(1);
            if old == 0 {
                break;
            }
            if _strnicmp((*t).buf.wrapping_offset(i as isize), s, len as usize) == 0 {
                return i;
            }
        }
        return -1;
    }
    let mut i = 0;
    while i < (*t).max_len {
        if _strnicmp((*t).buf.wrapping_offset(i as isize), s, len as usize) == 0 {
            return i;
        }
        i += 1;
    }
    -1
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_String_trim_left(t: *mut PsString) {
    count(F_S_TRIM_LEFT);
    s_trim_left(t);
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_String_trim_right(t: *mut PsString) {
    count(F_S_TRIM_RIGHT);
    s_trim_right(t);
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_String_to_float(t: *const PsString) -> f32 {
    count(F_S_TO_FLOAT);
    if (*t).buf.is_null() {
        return 0.0;
    }
    atof((*t).buf) as f32
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_String_trim(t: *mut PsString) {
    count(F_S_TRIM);
    s_trim_right(t);
    s_trim_left(t);
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_String_clear_thunk(t: *const PsString) -> bool {
    count(F_S_CLEAR_THUNK);
    s_empty(t)
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_String_assign_String(t: *mut PsString, other: *const PsString) -> *mut PsString {
    count(F_S_ASSIGN_STRING);
    if other != t as *const PsString {
        if (*other).max_len == (*t).max_len {
            if (*t).max_len != 0 {
                strcpy((*t).buf, (*other).buf);
            }
        } else {
            s_free(t);
            s_assign_n(t, (*other).buf, -1);
        }
    }
    t
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_String_assign_cstr(t: *mut PsString, s: *const c_char) -> *mut PsString {
    count(F_S_ASSIGN_CSTR);
    s_assign_cstr(t, s)
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_String_assign_char_op(t: *mut PsString, c: c_char) -> *mut PsString {
    count(F_S_ASSIGN_CHAR_OP);
    if (*t).max_len == 1 {
        let p = (*t).buf;
        *p = c;
        *p.add(1) = 0;
    } else {
        s_free(t);
        s_assign_char(t, c);
    }
    t
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_String_index(t: *mut PsString, n: c_int) -> *mut c_char {
    count(F_S_INDEX);
    s_index(t, n)
}

// The comparisons ignore case; an empty String (max_len 0) or NULL / "" compares below any other text. Each is one of
// three shapes; `ab` is the result when both sides have text, `rest` when exactly one has.
#[inline(always)]
unsafe fn cmp_ss(a: *const PsString, b: *const PsString, both_empty: bool, ab: fn(c_int) -> bool, rest: bool) -> bool {
    if (*a).max_len == 0 && (*b).max_len == 0 {
        return both_empty;
    }
    if (*a).max_len != 0 && (*b).max_len != 0 {
        return ab(_stricmp((*a).buf, (*b).buf));
    }
    rest
}
#[inline(always)]
unsafe fn cmp_cs(s: *const c_char, b: *const PsString, both_empty: bool, ab: fn(c_int) -> bool, rest: bool) -> bool {
    if (s.is_null() || *s == 0) && (*b).max_len == 0 {
        return both_empty;
    }
    if !s.is_null() && (*b).max_len != 0 {
        return ab(_stricmp(s, (*b).buf));
    }
    rest
}
#[inline(always)]
unsafe fn cmp_sc(a: *const PsString, s: *const c_char, both_empty: bool, ab: fn(c_int) -> bool, rest: bool) -> bool {
    if (*a).max_len == 0 && (s.is_null() || *s == 0) {
        return both_empty;
    }
    if (*a).max_len != 0 && !s.is_null() {
        return ab(_stricmp((*a).buf, s));
    }
    rest
}
fn r_eq(r: c_int) -> bool { r == 0 }
fn r_ne(r: c_int) -> bool { r != 0 }
fn r_lt(r: c_int) -> bool { r < 0 }
fn r_gt(r: c_int) -> bool { r > 0 }
fn r_le(r: c_int) -> bool { r <= 0 }
fn r_ge(r: c_int) -> bool { r >= 0 }

#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_String_eq(a: *const PsString, b: *const PsString) -> bool {
    count(F_CMP0);
    cmp_ss(a, b, true, r_eq, false)
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_cstr_eq_String(s: *const c_char, b: *const PsString) -> bool {
    count(F_CMP0 + 1);
    cmp_cs(s, b, true, r_eq, false)
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_String_eq_cstr(a: *const PsString, s: *const c_char) -> bool {
    count(F_CMP0 + 2);
    cmp_sc(a, s, true, r_eq, false)
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_String_ne(a: *const PsString, b: *const PsString) -> bool {
    count(F_CMP0 + 3);
    cmp_ss(a, b, false, r_ne, true)
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_cstr_ne_String(s: *const c_char, b: *const PsString) -> bool {
    count(F_CMP0 + 4);
    cmp_cs(s, b, false, r_ne, true)
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_String_ne_cstr(a: *const PsString, s: *const c_char) -> bool {
    count(F_CMP0 + 5);
    cmp_sc(a, s, false, r_ne, true)
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_String_lt(a: *const PsString, b: *const PsString) -> bool {
    count(F_CMP0 + 6);
    let rest = (*a).max_len == 0;
    cmp_ss(a, b, false, r_lt, rest)
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_cstr_lt_String(s: *const c_char, b: *const PsString) -> bool {
    count(F_CMP0 + 7);
    let rest = (*b).max_len > 0;
    cmp_cs(s, b, false, r_lt, rest)
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_String_lt_cstr(a: *const PsString, s: *const c_char) -> bool {
    count(F_CMP0 + 8);
    let rest = (*a).max_len == 0;
    cmp_sc(a, s, false, r_lt, rest)
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_String_gt(a: *const PsString, b: *const PsString) -> bool {
    count(F_CMP0 + 9);
    let rest = (*b).max_len == 0;
    cmp_ss(a, b, false, r_gt, rest)
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_cstr_gt_String(s: *const c_char, b: *const PsString) -> bool {
    count(F_CMP0 + 10);
    let rest = (*b).max_len == 0;
    cmp_cs(s, b, false, r_gt, rest)
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_String_gt_cstr(a: *const PsString, s: *const c_char) -> bool {
    count(F_CMP0 + 11);
    let rest = (*a).max_len > 0;
    cmp_sc(a, s, false, r_gt, rest)
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_String_le(a: *const PsString, b: *const PsString) -> bool {
    count(F_CMP0 + 12);
    let rest = (*b).max_len > 0;
    cmp_ss(a, b, true, r_le, rest)
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_cstr_le_String(s: *const c_char, b: *const PsString) -> bool {
    count(F_CMP0 + 13);
    let rest = (*b).max_len > 0;
    cmp_cs(s, b, true, r_le, rest)
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_String_le_cstr(a: *const PsString, s: *const c_char) -> bool {
    count(F_CMP0 + 14);
    // Inverted for one empty side, as the original (notes).
    let rest = (*a).max_len != 0;
    cmp_sc(a, s, true, r_le, rest)
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_String_ge(a: *const PsString, b: *const PsString) -> bool {
    count(F_CMP0 + 15);
    let rest = (*a).max_len != 0;
    cmp_ss(a, b, true, r_ge, rest)
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_cstr_ge_String(s: *const c_char, b: *const PsString) -> bool {
    count(F_CMP0 + 16);
    let rest = (*b).max_len == 0;
    cmp_cs(s, b, true, r_ge, rest)
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_String_ge_cstr(a: *const PsString, s: *const c_char) -> bool {
    count(F_CMP0 + 17);
    let rest = (*a).max_len != 0;
    cmp_sc(a, s, true, r_ge, rest)
}

// ---- TextBuffer -----------------------------------------------------------------------------------------------------

unsafe fn tb_clear(t: *mut TextBuffer) {
    (*t).length = 0;
    (*t).num_lines = 1;
    *(*t).buf = 0;
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_TextBuffer_clear(t: *mut TextBuffer) {
    count(F_TB_CLEAR);
    tb_clear(t);
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_TextBuffer_get_text(t: *mut TextBuffer) -> *mut c_char {
    count(F_TB_GET_TEXT);
    (*t).buf
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_TextBuffer_get_length(t: *mut TextBuffer) -> c_int {
    count(F_TB_GET_LENGTH);
    (*t).length
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_TextBuffer_append(t: *mut TextBuffer, s: *const c_char) {
    count(F_TB_APPEND);
    let len = slen(s);
    if (*t).length + len + 1 < (*t).size {
        for i in 0..len.max(0) as isize {
            if at(s, i) == CH_LF {
                (*t).num_lines += 1;
            }
        }
        if (*t).max_lines > 0 && (*t).num_lines > (*t).max_lines {
            let mut drop = (*t).num_lines - (*t).max_lines;
            let mut i = 0;
            while i < (*t).length {
                if at((*t).buf, i as isize) == CH_LF {
                    drop -= 1;
                    if drop == 0 {
                        break;
                    }
                }
                i += 1;
            }
            if i >= (*t).length {
                // Fewer newlines than lines to drop: the copy starts past the terminator (an out-of-range read).
                count(EV_TB_DROP_PAST);
            }
            strcpy((*t).buf, (*t).buf.offset((i + 1) as isize));
            (*t).length += -1 - i;
            (*t).num_lines = (*t).max_lines;
        }
        strcat((*t).buf, s);
        (*t).length += len;
    } else {
        tb_clear(t);
        strcpy((*t).buf, c"Buffer overrun!".as_ptr());
        (*t).length = slen((*t).buf);
    }
}

// ---- TextFile (parse.cpp) -------------------------------------------------------------------------------------------

unsafe fn tf_skip_block_comment(t: *mut TextFile) {
    while cur(t) != 0 {
        if cur(t) == b'*' as i8 && at((*t).cursor, 1) == b'/' as i8 {
            break;
        }
        if cur(t) == CH_CR {
            (*t).line += 1;
        }
        adv(t, 1);
    }
    if cur(t) != 0 {
        adv(t, 2);
    }
}
#[inline(always)]
fn space_or_ctl(c: i8) -> bool {
    // Space and 0x09-0x0c (a CR is not in this test).
    c == b' ' as i8 || (c >= b'\t' as i8 && c < CH_CR)
}
unsafe fn tf_skip_spaces(t: *mut TextFile, count_cr: bool) {
    loop {
        let c = cur(t);
        if c == 0 {
            break;
        }
        if space_or_ctl(c) {
            adv(t, 1);
        } else if count_cr && c == CH_CR {
            adv(t, 1);
            (*t).line += 1;
        } else if c == b'/' as i8 && at((*t).cursor, 1) == b'/' as i8 {
            while cur(t) != 0 && cur(t) != CH_CR {
                adv(t, 1);
            }
        } else if c == b'/' as i8 && at((*t).cursor, 1) == b'*' as i8 {
            adv(t, 2);
            tf_skip_block_comment(t);
        } else {
            break;
        }
    }
}
#[inline(always)]
unsafe fn tf_ws(t: *mut TextFile) {
    tf_skip_spaces(t, true);
}
unsafe fn tf_skip_to(t: *mut TextFile, str: *const c_char, stop: *const c_char) -> bool {
    if ((*t).cursor as isize).wrapping_sub((*t).buffer as isize) > (*t).size as isize {
        return false;
    }
    let p = strstr((*t).cursor, str);
    if p.is_null() {
        return false;
    }
    if !stop.is_null() {
        let q = strstr((*t).cursor, stop);
        if !q.is_null() && q < p {
            return false;
        }
    }
    while (*t).cursor != p {
        let c = cur(t);
        adv(t, 1);
        if c == CH_CR {
            (*t).line += 1;
        }
    }
    true
}
unsafe fn tf_rewind(t: *mut TextFile) {
    if !(*t).buffer.is_null() {
        (*t).line = 1;
        (*t).cursor = (*t).buffer;
    }
}
unsafe fn tf_skip_to_wrap(t: *mut TextFile, str: *const c_char) -> bool {
    if tf_skip_to(t, str, null()) {
        return true;
    }
    let (line, cursor) = ((*t).line, (*t).cursor);
    tf_rewind(t);
    if tf_skip_to(t, str, null()) {
        return true;
    }
    (*t).line = line;
    (*t).cursor = cursor;
    false
}
unsafe fn tf_error(t: *mut TextFile, expected: *const c_char) -> ! {
    let mut found = [0 as c_char; 44];
    let mut prior = [0 as c_char; 44];
    let mut msg = [0 as c_char; 256];
    let cursor = (*t).cursor;
    let mut past = false;
    let mut i = 0isize;
    while i < 40 {
        // The copy takes 40 bytes, past the terminator too (out of the buffer near its end).
        let c = *cursor.wrapping_offset(i) as i8;
        if c == 0 && i < 39 {
            past = true;
        }
        found[i as usize] = if c != 0 && c < b' ' as i8 { 0x16 } else { c as c_char };
        i += 1;
    }
    found[i as usize] = 0;
    if past {
        count(EV_ERROR_PAST_END);
    }
    let mut start = cursor.wrapping_sub(40);
    if start < (*t).buffer {
        start = (*t).buffer;
    }
    i = 0;
    while i < 40 && start != cursor {
        let c = *start as i8;
        prior[i as usize] = if c < b' ' as i8 { 0x16 } else { c as c_char };
        start = start.wrapping_add(1);
        i += 1;
    }
    prior[i as usize] = 0;
    sprintf!(msg.as_mut_ptr(),
        c"Parsing file \"%s\", at line #%d\nExpected %s but found this text:\n\n[%s]\n\nPrior text was this:\n\n[%s]\n".as_ptr(),
        (*t).filename.as_ptr(), (*t).line, expected, found.as_ptr(), prior.as_ptr());
    vsdk_error(582, msg.as_ptr())
}
unsafe fn tf_accept(t: *mut TextFile, str: *const c_char) -> bool {
    let len = slen(str);
    tf_ws(t);
    let m = _strnicmp((*t).cursor, str, len as usize) == 0;
    if m {
        adv(t, len as isize);
    }
    m
}
unsafe fn tf_expect(t: *mut TextFile, str: *const c_char) {
    let mut buf = [0 as c_char; 256];
    if !tf_accept(t, str) {
        sprintf!(buf.as_mut_ptr(), c"\"%s\"".as_ptr(), str);
        tf_error(t, buf.as_ptr());
    }
}
unsafe fn tf_read_line(t: *mut TextFile, dest: *mut c_char, dest_size: i32) -> bool {
    if cur(t) == 0 {
        return false;
    }
    let c = (*t).cursor;
    let mut len = 0i32;
    while at(c, len as isize) != 0 && at(c, len as isize) != CH_CR {
        len += 1;
    }
    if len >= dest_size {
        return false;
    }
    strncpy(dest, c, len as usize);
    *dest.offset(len as isize) = 0;
    adv(t, len as isize);
    if cur(t) == CH_CR {
        (*t).line += 1;
        adv(t, 1);
        if cur(t) == CH_LF {
            adv(t, 1);
        }
    }
    true
}
unsafe fn tf_skip_line(t: *mut TextFile, out: *mut PsString) -> bool {
    if cur(t) == 0 {
        s_assign_cstr(out, c"".as_ptr());
        return false;
    }
    let c = (*t).cursor;
    let mut len = 0i32;
    while at(c, len as isize) != 0 && at(c, len as isize) != CH_CR {
        len += 1;
    }
    s_assign_n(out, c, len);
    adv(t, len as isize);
    if cur(t) == CH_CR {
        (*t).line += 1;
        adv(t, 1);
        if cur(t) == CH_LF {
            adv(t, 1);
        }
    }
    true
}
unsafe fn tf_parse_int(t: *mut TextFile) -> i32 {
    let mut neg = false;
    let mut value = 0i32;
    let mut digits = 0;
    tf_ws(t);
    if cur(t) == b'-' as i8 {
        adv(t, 1);
        neg = true;
    }
    let c0 = (*t).cursor;
    if at(c0, 0) == b'0' as i8 && (at(c0, 1) == b'x' as i8 || at(c0, 1) == b'X' as i8) {
        adv(t, 2);
        while !strchr(HEX_DIGITS, cur(t) as c_int).is_null() {
            digits += 1;
            let c = cur(t);
            if c == 0 {
                count(EV_HEX_NUL);
            }
            let ci = c as i32;
            if c >= b'0' as i8 && c <= b'9' as i8 {
                value = value.wrapping_mul(16).wrapping_add(ci).wrapping_sub(b'0' as i32);
            } else if c >= b'a' as i8 && c <= b'f' as i8 {
                value = value.wrapping_mul(16).wrapping_add(ci).wrapping_sub(b'a' as i32).wrapping_add(10);
            } else {
                value = value.wrapping_mul(16).wrapping_add(ci).wrapping_sub(b'A' as i32).wrapping_add(10);
            }
            adv(t, 1);
        }
    } else {
        while cur(t) >= b'0' as i8 && cur(t) <= b'9' as i8 {
            digits += 1;
            value = value.wrapping_mul(10).wrapping_add(cur(t) as i32).wrapping_sub(b'0' as i32);
            adv(t, 1);
        }
    }
    let mut result = value;
    if neg {
        result = value.wrapping_neg();
    }
    if digits == 0 {
        tf_error(t, c"an integer".as_ptr());
    }
    result
}
unsafe fn tf_parse_float(t: *mut TextFile) -> f32 {
    tf_ws(t);
    let mut neg = false;
    if cur(t) == b'-' as i8 {
        adv(t, 1);
        neg = true;
    }
    let mut whole: i32;
    if cur(t) == b'.' as i8 {
        whole = 0;
    } else {
        whole = tf_parse_int(t);
        if cur(t) != b'.' as i8 {
            if neg {
                whole = whole.wrapping_neg();
            }
            return whole as f32;
        }
    }
    // D27231: frac and scale unrounded (doubles in the 64-bit build, the x87 stack in the original).
    let mut frac: f64 = 0.0f32 as f64;
    let mut scale: f64 = 0.1f32 as f64;
    adv(t, 1);
    while cur(t) >= b'0' as i8 && cur(t) <= b'9' as i8 {
        frac += (cur(t) as i32 - b'0' as i32) as f64 * scale;
        scale *= 0.1f32 as f64;
        adv(t, 1);
    }
    if neg {
        whole = whole.wrapping_neg();
        frac = -frac;
    }
    (frac + whole as f64) as f32
}
unsafe fn tf_parse_vector(t: *mut TextFile, v: *mut Vector3) {
    tf_ws(t);
    if cur(t) != b'<' as i8 {
        tf_error(t, c"a vector".as_ptr());
    }
    adv(t, 1);
    (*v).x = tf_parse_float(t);
    tf_accept(t, c",".as_ptr());
    (*v).y = tf_parse_float(t);
    tf_accept(t, c",".as_ptr());
    (*v).z = tf_parse_float(t);
    tf_ws(t);
    if cur(t) != b'>' as i8 {
        tf_error(t, c"a vector terminator".as_ptr());
    }
    adv(t, 1);
}
/// The length up to the close char (stopping at a CR or the end); Error when the close char is not there.
unsafe fn tf_open_delimited(t: *mut TextFile, open_quote: c_char, close_quote: c_char) -> i32 {
    tf_ws(t);
    if cur(t) != open_quote as i8 {
        tf_error(t, c"a string".as_ptr());
    }
    adv(t, 1);
    let c = (*t).cursor;
    let close = close_quote as i8;
    let mut len = 0i32;
    while at(c, len as isize) != 0 && at(c, len as isize) != CH_CR && at(c, len as isize) != close {
        len += 1;
    }
    if at(c, len as isize) != close {
        tf_error(t, c"a string terminator".as_ptr());
    }
    len
}
unsafe fn tf_parse_delimited_string(t: *mut TextFile, out: *mut PsString, open_quote: c_char, close_quote: c_char) -> i32 {
    let len = tf_open_delimited(t, open_quote, close_quote);
    s_assign_n(out, (*t).cursor, len);
    adv(t, len as isize + 1);
    len
}
unsafe fn tf_parse_string(t: *mut TextFile, dest: *mut c_char, size: i32, open_quote: c_char, close_quote: c_char) -> i32 {
    let mut error = [0 as c_char; 256];
    let len = tf_open_delimited(t, open_quote, close_quote);
    if len >= size {
        sprintf!(error.as_mut_ptr(), c"Not enough storage provided (%d) for parsed C string (len=%d)".as_ptr(), size, len);
        vsdk_error(1171, error.as_ptr());
    }
    strncpy(dest, (*t).cursor, len as usize);
    adv(t, len as isize + 1);
    *dest.offset(len as isize) = 0;
    len
}
unsafe fn tf_parse_multiline(t: *mut TextFile, out: *mut PsString, terminator: *const c_char) {
    let mut error = [0 as c_char; 256];
    tf_ws(t);
    let (pline, pcursor) = ((*t).line, (*t).cursor);
    if !tf_skip_to(t, terminator, null()) {
        (*t).line = pline;
        (*t).cursor = pcursor;
        sprintf!(error.as_mut_ptr(), c"multiline terminator \"%s\"".as_ptr(), terminator);
        tf_error(t, error.as_ptr());
    }
    let start = pcursor;
    let mut len = ((*t).cursor as isize).wrapping_sub(start as isize) as i32;
    let mut p = (*t).cursor.wrapping_sub(1);
    loop {
        let c = *p as i8;
        if !(c == b' ' as i8 || (c >= b'\t' as i8 && c <= CH_CR)) {
            break;
        }
        // No lower bound, as the C++: with the terminator right after the skipped whitespace it walks before start.
        p = p.wrapping_sub(1);
        len -= 1;
    }
    if len <= 0 {
        count(EV_MULTILINE_BEFORE);
    }
    s_assign_n(out, start, len);
    adv(t, strlen(terminator) as isize);
}
unsafe fn tf_list_open(t: *mut TextFile, what: *const c_char) {
    tf_ws(t);
    if cur(t) != b'(' as i8 {
        tf_error(t, what);
    }
    adv(t, 1);
    tf_ws(t);
}
unsafe fn tf_list_close(t: *mut TextFile, what: *const c_char) {
    if cur(t) != b')' as i8 {
        tf_error(t, what);
    }
    adv(t, 1);
}
#[inline(always)]
unsafe fn list_more(t: *mut TextFile) -> bool {
    cur(t) != 0 && cur(t) != b')' as i8
}

#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_SkipBlockComment(t: *mut TextFile) {
    count(F_SKIP_BLOCK_COMMENT);
    tf_skip_block_comment(t);
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_SkipSpaces(t: *mut TextFile) {
    count(F_SKIP_SPACES);
    tf_skip_spaces(t, false);
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_SkipWhitespace(t: *mut TextFile) {
    count(F_SKIP_WHITESPACE);
    tf_ws(t);
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_SkipToNextLine(t: *mut TextFile) {
    count(F_SKIP_TO_NEXT_LINE);
    while cur(t) != CH_CR {
        let c = cur(t);
        adv(t, 1);
        if c == 0 {
            return;
        }
    }
    (*t).line += 1;
    // The original's defect: the LF test reads the CR itself, so the cursor stays on the CR.
    if cur(t) == CH_LF {
        adv(t, 1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_SkipToWrap(t: *mut TextFile, str: *const c_char) -> bool {
    count(F_SKIP_TO_WRAP);
    tf_skip_to_wrap(t, str)
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_SkipTo(t: *mut TextFile, str: *const c_char, stop: *const c_char) -> bool {
    count(F_SKIP_TO);
    tf_skip_to(t, str, stop)
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_SkipPastWrap(t: *mut TextFile, str: *const c_char) -> bool {
    count(F_SKIP_PAST_WRAP);
    if tf_skip_to_wrap(t, str) {
        tf_expect(t, str);
        return true;
    }
    false
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_SkipPast(t: *mut TextFile, str: *const c_char, stop: *const c_char) -> bool {
    count(F_SKIP_PAST);
    if tf_skip_to(t, str, stop) {
        tf_expect(t, str);
        return true;
    }
    false
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_CopyUntil(t: *mut TextFile, dest: *mut c_char, size: c_int, str: *const c_char, stop: *const c_char) -> c_int {
    count(F_COPY_UNTIL);
    let start = (*t).cursor;
    if !tf_skip_to(t, str, stop) {
        tf_read_line(t, dest, size);
        return slen(dest);
    }
    let len = ((*t).cursor as isize).wrapping_sub(start as isize) as i32;
    strncpy(dest, start, len as usize);
    *dest.offset(len as isize) = 0;
    len
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_GetPosition(t: *mut TextFile, pos: *mut TextFilePosition) {
    count(F_GET_POSITION);
    (*pos).line = (*t).line;
    (*pos).cursor = (*t).cursor;
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_SetPosition(t: *mut TextFile, pos: *mut TextFilePosition) {
    count(F_SET_POSITION);
    (*t).line = (*pos).line;
    (*t).cursor = (*pos).cursor;
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_Close(t: *mut TextFile) {
    count(F_CLOSE);
    // A blasted buffer is not freed.
    if !(*t).buffer.is_null() && file_blast_buffer.is_null() {
        parse_strings_deallocate_from_commonblock((*t).buffer as *mut c_void);
    }
    (*t).buffer = null_mut();
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_Rewind(t: *mut TextFile) {
    count(F_REWIND);
    tf_rewind(t);
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_Error(t: *mut TextFile, expected: *const c_char) {
    count(F_ERROR);
    tf_error(t, expected)
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_SkipLine(t: *mut TextFile, out: *mut PsString) -> bool {
    count(F_SKIP_LINE);
    tf_skip_line(t, out)
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_ReadLine(t: *mut TextFile, dest: *mut c_char, dest_size: c_int) -> bool {
    count(F_READ_LINE);
    tf_read_line(t, dest, dest_size)
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_SkipWhitespaceAndLine(t: *mut TextFile, out: *mut PsString) -> bool {
    count(F_SKIP_WHITESPACE_AND_LINE);
    tf_ws(t);
    tf_skip_line(t, out)
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_ReadNextLine(t: *mut TextFile, dest: *mut c_char, dest_size: c_int) -> bool {
    count(F_READ_NEXT_LINE);
    tf_ws(t);
    tf_read_line(t, dest, dest_size)
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_Peek(t: *mut TextFile, str: *const c_char) -> bool {
    count(F_PEEK);
    // strlen before the whitespace skip.
    let len = slen(str);
    tf_ws(t);
    _strnicmp((*t).cursor, str, len as usize) == 0
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_Accept(t: *mut TextFile, str: *const c_char) -> bool {
    count(F_ACCEPT);
    tf_accept(t, str)
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_AcceptQuoted(t: *mut TextFile, str: *const c_char) -> bool {
    count(F_ACCEPT_QUOTED);
    tf_ws(t);
    if cur(t) != b'"' as i8 {
        return false;
    }
    let (pline, pcursor) = ((*t).line, (*t).cursor);
    adv(t, 1);
    let mut m = tf_accept(t, str);
    if m && cur(t) != b'"' as i8 {
        m = false;
    }
    (*t).line = pline;
    (*t).cursor = pcursor;
    if !m {
        return false;
    }
    // strlen + 2: Accept's whitespace skip after the quote is not counted (the original's misplaced cursor).
    adv(t, (strlen(str) + 2) as isize);
    true
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_Expect(t: *mut TextFile, str: *const c_char) {
    count(F_EXPECT);
    tf_expect(t, str);
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_ParseBool(t: *mut TextFile) -> bool {
    count(F_PARSE_BOOL);
    tf_ws(t);
    if tf_accept(t, c"true".as_ptr()) || tf_accept(t, c"yes".as_ptr()) {
        return true;
    }
    if tf_accept(t, c"false".as_ptr()) || tf_accept(t, c"no".as_ptr()) {
        return false;
    }
    tf_error(t, c"a boolean value".as_ptr())
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_ParseInt(t: *mut TextFile) -> c_int {
    count(F_PARSE_INT);
    tf_parse_int(t)
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_ParseUInt(t: *mut TextFile) -> u32 {
    count(F_PARSE_UINT);
    let mut digits = 0;
    let mut value = 0u32;
    tf_ws(t);
    let c0 = (*t).cursor;
    if at(c0, 0) == b'0' as i8 && (at(c0, 1) == b'x' as i8 || at(c0, 1) == b'X' as i8) {
        adv(t, 2);
        while !strchr(HEX_DIGITS, cur(t) as c_int).is_null() {
            digits += 1;
            let c = cur(t);
            if c == 0 {
                count(EV_HEX_NUL);
            }
            let ci = c as i32 as u32;
            if c >= b'0' as i8 && c <= b'9' as i8 {
                value = value.wrapping_mul(16).wrapping_add(ci).wrapping_sub(b'0' as u32);
            } else if c >= b'a' as i8 && c <= b'f' as i8 {
                value = value.wrapping_mul(16).wrapping_add(ci).wrapping_sub(b'a' as u32).wrapping_add(10);
            } else {
                value = value.wrapping_mul(16).wrapping_add(ci).wrapping_sub(b'A' as u32).wrapping_add(10);
            }
            adv(t, 1);
        }
    } else {
        while cur(t) >= b'0' as i8 && cur(t) <= b'9' as i8 {
            digits += 1;
            value = value.wrapping_mul(10).wrapping_add(cur(t) as i32 as u32).wrapping_sub(b'0' as u32);
            adv(t, 1);
        }
    }
    if digits == 0 {
        tf_error(t, c"a uint".as_ptr());
    }
    value
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_ParseFloat(t: *mut TextFile) -> f32 {
    count(F_PARSE_FLOAT);
    tf_parse_float(t)
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_ParseVector(t: *mut TextFile, v: *mut Vector3) {
    count(F_PARSE_VECTOR);
    tf_parse_vector(t, v);
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_ParseMatrix(t: *mut TextFile, m: *mut Matrix) {
    count(F_PARSE_MATRIX);
    tf_ws(t);
    if cur(t) != b'[' as i8 {
        tf_error(t, c"a matrix".as_ptr());
    }
    adv(t, 1);
    tf_parse_vector(t, &mut (*m).rvec);
    tf_accept(t, c",".as_ptr());
    tf_parse_vector(t, &mut (*m).uvec);
    tf_accept(t, c",".as_ptr());
    tf_parse_vector(t, &mut (*m).fvec);
    tf_ws(t);
    if cur(t) != b']' as i8 {
        tf_error(t, c"a matrix terminator".as_ptr());
    }
    adv(t, 1);
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_ParseDelimitedString(t: *mut TextFile, out: *mut PsString, open_quote: c_char, close_quote: c_char) -> c_int {
    count(F_PARSE_DELIMITED_STRING);
    tf_parse_delimited_string(t, out, open_quote, close_quote)
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_ParseString(t: *mut TextFile, dest: *mut c_char, size: c_int, open_quote: c_char, close_quote: c_char) -> c_int {
    count(F_PARSE_STRING);
    tf_parse_string(t, dest, size, open_quote, close_quote)
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_ParseMultiline(t: *mut TextFile, out: *mut PsString, terminator: *const c_char) {
    count(F_PARSE_MULTILINE);
    tf_parse_multiline(t, out, terminator);
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_ParseMultilineJoined(t: *mut TextFile, out: *mut PsString, terminator: *const c_char) {
    count(F_PARSE_MULTILINE_JOINED);
    tf_parse_multiline(t, out, terminator);
    // CR -> space, LF dropped, through the bounds-checked operator[] (an index past max_len writes the spare char).
    let n = if (*out).buf.is_null() { 0 } else { slen((*out).buf) };
    let mut j = 0;
    for i in 0..n {
        let c = *s_index(out, i) as i8;
        if c == CH_CR {
            *s_index(out, j) = b' ' as c_char;
            j += 1;
        } else if c != CH_LF {
            *s_index(out, j) = c as c_char;
            j += 1;
        }
    }
    *s_index(out, j) = 0;
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_ParseStringList(t: *mut TextFile, list: *mut PsString, max_count: c_int) -> c_int {
    count(F_PARSE_STRING_LIST);
    tf_list_open(t, c"a string list".as_ptr());
    let mut n = 0i32;
    while list_more(t) {
        // max_count is not checked (as the C++); the event counts a list longer than it.
        if n == max_count {
            count(EV_LIST_OVER_MAX);
        }
        tf_parse_delimited_string(t, list.wrapping_offset(n as isize), b'"' as c_char, b'"' as c_char);
        n += 1;
        tf_ws(t);
    }
    tf_list_close(t, c"a string list terminator".as_ptr());
    n
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_ParseIntList(t: *mut TextFile, list: *mut i32, max_count: c_int, lookup: IntLookup) -> c_int {
    count(F_PARSE_INT_LIST);
    let mut name = [0 as c_char; 256];
    tf_list_open(t, c"an integer list".as_ptr());
    let mut n = 0i32;
    while list_more(t) {
        if n == max_count {
            count(EV_LIST_OVER_MAX);
        }
        if cur(t) == b'"' as i8 {
            let (pline, pcursor) = ((*t).line, (*t).cursor);
            tf_parse_string(t, name.as_mut_ptr(), 256, b'"' as c_char, b'"' as c_char);
            let ok = match lookup {
                None => false,
                Some(f) => f(list.wrapping_offset(n as isize), n, name.as_ptr()),
            };
            if !ok {
                (*t).line = pline;
                (*t).cursor = pcursor;
                tf_error(t, c"an integer list element".as_ptr());
            }
        } else {
            *list.wrapping_offset(n as isize) = tf_parse_int(t);
        }
        n += 1;
        tf_ws(t);
    }
    tf_list_close(t, c"an integer list terminator".as_ptr());
    n
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_ParseFloatList(t: *mut TextFile, list: *mut f32, max_count: c_int) -> c_int {
    count(F_PARSE_FLOAT_LIST);
    tf_list_open(t, c"a float list".as_ptr());
    let mut n = 0i32;
    while list_more(t) {
        if n == max_count {
            count(EV_LIST_OVER_MAX);
        }
        *list.wrapping_offset(n as isize) = tf_parse_float(t);
        n += 1;
        tf_ws(t);
    }
    tf_list_close(t, c"a float list terminator".as_ptr());
    n
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_ParseFlags(t: *mut TextFile, names: *const *const c_char, cnt: c_int) -> c_int {
    count(F_PARSE_FLAGS);
    let mut flags = 0i32;
    let mut name = [0 as c_char; 256];
    tf_list_open(t, c"a flags list".as_ptr());
    while list_more(t) {
        let (pline, pcursor) = ((*t).line, (*t).cursor);
        tf_parse_string(t, name.as_mut_ptr(), 256, b'"' as c_char, b'"' as c_char);
        let mut i = 0i32;
        while i < cnt {
            let nm = *names.offset(i as isize);
            // A NULL entry ends the search without an error.
            if nm.is_null() {
                break;
            }
            if _stricmp(name.as_ptr(), nm) == 0 {
                flags |= 1i32.wrapping_shl(i as u32);
                break;
            }
            i += 1;
        }
        if i >= cnt {
            (*t).line = pline;
            (*t).cursor = pcursor;
            tf_error(t, c"a valid flag name".as_ptr());
        }
        tf_ws(t);
    }
    tf_list_close(t, c"a flags list terminator".as_ptr());
    flags
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_ParseTypeString(t: *mut TextFile, types: *const *const c_char, cnt: c_int) -> c_int {
    count(F_PARSE_TYPE_STRING);
    let mut name = [0 as c_char; 256];
    tf_ws(t);
    let (pline, pcursor) = ((*t).line, (*t).cursor);
    tf_parse_string(t, name.as_mut_ptr(), 256, b'"' as c_char, b'"' as c_char);
    let mut i = 0i32;
    while i < cnt {
        let ty = *types.offset(i as isize);
        if ty.is_null() {
            break;
        }
        if _stricmp(name.as_ptr(), ty) == 0 {
            return i;
        }
        i += 1;
    }
    (*t).line = pline;
    (*t).cursor = pcursor;
    tf_error(t, c"a valid type string".as_ptr())
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_bool_to_cstr(dest: *mut c_char, _size: c_int, b: bool) {
    count(F_BOOL_TO_CSTR);
    strcpy(dest, if b { c"true".as_ptr() } else { c"false".as_ptr() });
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_vector3_to_cstr(dest: *mut c_char, _size: c_int, v: *const Vector3, precision: c_int) {
    count(F_VECTOR3_TO_CSTR);
    let mut buf = [0 as c_char; 64];
    sprintf!(buf.as_mut_ptr(), c"< %.*f, %.*f, %.*f >".as_ptr(), precision, (*v).x as f64, precision, (*v).y as f64, precision,
        (*v).z as f64);
    strcpy(dest, buf.as_ptr());
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_matrix3_to_cstr(dest: *mut c_char, _size: c_int, m: *const Matrix, p: c_int) {
    count(F_MATRIX3_TO_CSTR);
    let mut buf = [0 as c_char; 512];
    let m = &*m;
    sprintf!(buf.as_mut_ptr(),
        c"\n\t[ < %.*f, %.*f, %.*f >\n\t  < %.*f, %.*f, %.*f >\n\t  < %.*f, %.*f, %.*f > ]".as_ptr(),
        p, m.rvec.x as f64, p, m.rvec.y as f64, p, m.rvec.z as f64,
        p, m.uvec.x as f64, p, m.uvec.y as f64, p, m.uvec.z as f64,
        p, m.fvec.x as f64, p, m.fvec.y as f64, p, m.fvec.z as f64);
    strcpy(dest, buf.as_ptr());
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_file_write_text_block(mut text: *const c_char, f: *mut c_void) {
    count(F_FILE_WRITE_TEXT_BLOCK);
    let brk = |c: i8| c == CH_CR || c == b' ' as i8;
    while *text != 0 {
        let mut n = slen(text);
        let mut i = n;
        if n > 70 {
            // One index for the search and the advance: the last space or CR at index <= 69 ends the line.
            i = 70;
            loop {
                if i == 0 {
                    i = -1;
                    break;
                }
                i -= 1;
                if brk(at(text, i as isize)) {
                    n = i;
                    i += 1;
                    break;
                }
            }
            if i < 0 {
                i = 70;
                while i < n {
                    if brk(at(text, i as isize)) {
                        n = i;
                        i += 1;
                        break;
                    }
                    i += 1;
                }
            }
        }
        parse_strings_file_write_line(f, text, n);
        text = text.offset(i as isize);
    }
    parse_strings_file_write_line(f, c"$end text".as_ptr(), -1);
    parse_strings_file_write_line(f, null(), -1);
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_AtEnd(t: *mut TextFile) -> c_int {
    count(F_AT_END);
    (cur(t) == 0) as c_int
}
#[no_mangle]
pub unsafe extern "C" fn rs_parse_strings_file_blast_into_buffer(buf: *mut c_char, size: c_int, name: *const c_char) {
    count(F_FILE_BLAST_INTO_BUFFER);
    let fname = core::ptr::addr_of_mut!(file_blast_filename) as *mut c_char;
    if buf.is_null() {
        file_blast_size = -1;
        file_blast_buffer = null_mut();
        strcpy(fname, c"".as_ptr());
        return;
    }
    file_blast_buffer = buf;
    file_blast_size = size;
    strcpy(fname, name);
    if parse_strings_packfile_read_whole_file(buf, size, name) == 0 {
        printf!(c"************************************************ ERROR BLASTING FILE INTO BUFFER!\n".as_ptr());
        file_blast_size = -1;
        file_blast_buffer = null_mut();
        strcpy(fname, c"".as_ptr());
    }
}
