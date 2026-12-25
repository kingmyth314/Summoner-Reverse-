//! The callbacks of modern/rust_localize.cpp as Rust, written by hand (round 15 stage 2, 2026-12-23). Compiled only with `retired_localize`,
//! under which the glue file is empty: the same symbols, so the module's declarations stay as they are. The C++ line stands above each.
//! Also here: `localize_init` and `localize_level_init` under their C++ names (the glue wrapped both), with the `SUMMONER_LOCALIZE_DUMP`
//! writer after them.
use crate::glue::cfmt;
use crate::localize::*;
use core::ffi::{c_char, c_int, c_void};
use core::ptr::addr_of_mut;

/// sizeof(TextFile) in the 64-bit build.
const TEXTFILE: usize = 0x58;
#[repr(C, align(16))]
struct TfStore([[u64; TEXTFILE / 8]; 2]);
/// `alignas(TextFile) static unsigned char tf_store[2][sizeof(TextFile)]; static bool tf_used[2];`
static mut TF_STORE: TfStore = TfStore([[0; TEXTFILE / 8]; 2]);
static mut TF_USED: [bool; 2] = [false; 2];

extern "C" {
    fn rs_mem_time_DebugError(file: *const c_char, line: c_int, msg: *const c_char);
    fn getenv(name: *const c_char) -> *const c_char;
    fn fopen(name: *const c_char, mode: *const c_char) -> *mut c_void;
    fn fclose(f: *mut c_void) -> c_int;
}
#[inline(always)] #[allow(non_snake_case)]
unsafe fn file_objects_TextFile_ctor(p: *mut c_void) { crate::file_objects::rs_file_objects_TextFile_ctor(p.cast()) }
#[inline(always)] #[allow(non_snake_case)]
unsafe fn file_objects_TextFile_dtor(p: *mut c_void) { crate::file_objects::rs_file_objects_TextFile_dtor(p.cast()) }
#[inline(always)] #[allow(non_snake_case)]
unsafe fn rs_file_objects_TextFile_Open(t: *mut c_void, name: *const u8, path_id: c_int) -> c_int { crate::file_objects::rs_file_objects_TextFile_Open(t.cast(), name.cast(), path_id) }
#[inline(always)] #[allow(non_snake_case)]
unsafe fn rs_parse_strings_Close(t: *mut c_void) { crate::parse_strings::rs_parse_strings_Close(t.cast()) }
#[inline(always)] #[allow(non_snake_case)]
unsafe fn rs_parse_strings_SkipTo(t: *mut c_void, s: *const u8, stop: *const u8) -> bool { crate::parse_strings::rs_parse_strings_SkipTo(t.cast(), s.cast(), stop.cast()) }
#[inline(always)] #[allow(non_snake_case)]
unsafe fn rs_parse_strings_Accept(t: *mut c_void, s: *const u8) -> bool { crate::parse_strings::rs_parse_strings_Accept(t.cast(), s.cast()) }
#[inline(always)] #[allow(non_snake_case)]
unsafe fn rs_parse_strings_ParseString(t: *mut c_void, dest: *mut u8, size: c_int, open_quote: c_char, close_quote: c_char) -> c_int { crate::parse_strings::rs_parse_strings_ParseString(t.cast(), dest.cast(), size, open_quote, close_quote) }

/// `int k = tf_used[0] ? 1 : 0; tf_used[k] = true; TextFile *tf = new (tf_store[k]) TextFile; tf->Open(name, 9999999); return tf;`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_localize_tf_open(name: *const u8) -> *mut u8 {
    let k = if TF_USED[0] { 1 } else { 0 };
    TF_USED[k] = true;
    let tf = addr_of_mut!(TF_STORE.0[k]).cast::<c_void>();
    file_objects_TextFile_ctor(tf);
    rs_file_objects_TextFile_Open(tf, name, 9999999); // 0x98967f, the "search every path" id
    tf.cast()
}

/// `tf->Close(); tf->~TextFile(); for (int k = 0; k < 2; k++) if (p == tf_store[k]) tf_used[k] = false;`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_localize_tf_close(p: *mut u8) {
    rs_parse_strings_Close(p.cast());
    file_objects_TextFile_dtor(p.cast());
    for k in 0..2 {
        if p == addr_of_mut!(TF_STORE.0[k]).cast::<u8>() {
            TF_USED[k] = false;
        }
    }
}

/// `return ((TextFile *)tf)->SkipTo(s, 0);`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_localize_tf_skip_to(tf: *mut u8, s: *const u8) -> i32 {
    rs_parse_strings_SkipTo(tf.cast(), s, core::ptr::null()) as i32
}

/// `return ((TextFile *)tf)->Accept(s);`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_localize_tf_accept(tf: *mut u8, s: *const u8) -> i32 {
    rs_parse_strings_Accept(tf.cast(), s) as i32
}

/// `return ((TextFile *)tf)->ParseString(dest, size, (char)open, (char)close);`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_localize_tf_parse_string(tf: *mut u8, dest: *mut u8, size: i32, open: i32, close: i32) -> i32 {
    rs_parse_strings_ParseString(tf.cast(), dest, size, open as c_char, close as c_char)
}

/// `printf("Setting language to %s\n", name);`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_localize_print_language(name: *const u8) {
    cfmt::printf!(c"Setting language to %s\n".as_ptr(), name);
}

/// `printf("!!!Not found!!! section: %s in file: %s\n", section, filename);`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_localize_print_not_found(section: *const u8, filename: *const u8) {
    cfmt::printf!(c"!!!Not found!!! section: %s in file: %s\n".as_ptr(), section, filename);
}

/// `for (;;) DebugError("D:\\projects\\Summoner\\pccode\\vsdk\\os\\stringpool.cpp", 233, "Length of string pool exceeded.");`
#[no_mangle]
pub unsafe extern "C" fn rs_cb_localize_string_pool_full() {
    loop {
        rs_mem_time_DebugError(c"D:\\projects\\Summoner\\pccode\\vsdk\\os\\stringpool.cpp".as_ptr(), 233,
                               c"Length of string pool exceeded.".as_ptr());
    }
}

// ---- The dump (SUMMONER_LOCALIZE_DUMP=<file>): the glue's dump_instance on the Rust's tables, the same text byte for byte ----

/// A string with the bytes outside 0x20..0x7e, and the backslash, as \xNN; at most `max` bytes of it.
unsafe fn esc(out: *mut c_char, cap: usize, s: *const u8, max: usize) {
    let mut n = 0usize;
    if s.is_null() {
        cfmt::snprintf!(out, cap, c"(null)".as_ptr());
        return;
    }
    let mut i = 0;
    while *s.add(i) != 0 && i < max && n + 5 < cap {
        let c = *s.add(i);
        if (0x20..0x7f).contains(&c) && c != b'\\' {
            *out.add(n) = c as c_char;
            n += 1;
        } else {
            n += cfmt::snprintf!(out.add(n), cap - n, c"\\x%02x".as_ptr(), c as u32) as usize;
        }
        i += 1;
    }
    *out.add(n) = 0;
}

unsafe fn dump_instance(f: *mut c_void, when: *const c_char) {
    static mut LINE: [c_char; 8192] = [0; 8192];
    let line = addr_of_mut!(LINE).cast::<c_char>();
    const TEXT: usize = 0xa000; // the text buffer's bytes
    let strs = rs_localize_strings_table();
    let base = rs_localize_text_base() as usize;
    cfmt::fprintf!(f, c"== localize %s (language %d, french_punct %d)\n".as_ptr(), when, (*rs_localize_state()).language,
                   rs_localize_french_punct_value() as i32);
    for i in 0..1000 {
        let s = *strs.add(i) as *const u8;
        let p = s as usize;
        if p != 0 && base != 0 && p >= base + TEXT && p <= base + TEXT + 1 {
            cfmt::fprintf!(f, c"s %d @%d (past the end)\n".as_ptr(), i as i32, p.wrapping_sub(base) as i32);
            continue;
        }
        esc(line, 8192, s, 4000);
        if p != 0 && base != 0 && p >= base && p < base + TEXT {
            cfmt::fprintf!(f, c"s %d @%d %s\n".as_ptr(), i as i32, p.wrapping_sub(base) as i32, line);
        } else {
            cfmt::fprintf!(f, c"s %d %s\n".as_ptr(), i as i32, line);
        }
    }
    for (t, name) in [c"topic", c"script", c"quest", c"item"].into_iter().enumerate() {
        let tab = rs_localize_table(t as i32);
        for b in 0..0xfd {
            let mut n = *tab.add(b);
            while !n.is_null() {
                esc(line, 8192, (*n).text, 4000);
                cfmt::fprintf!(f, c"t %s %d %08x %s\n".as_ptr(), name.as_ptr(), b as i32, (*n).hash as u32, line);
                n = (*n).next;
            }
        }
    }
}

unsafe fn dump(when: *const c_char) {
    let path = getenv(c"SUMMONER_LOCALIZE_DUMP".as_ptr());
    if path.is_null() || *path == 0 {
        return;
    }
    let f = fopen(path, c"a".as_ptr());
    if !f.is_null() {
        dump_instance(f, when);
        fclose(f);
    }
}

/// `rs_localize_level_init(script_name); char when[160]; snprintf(when, sizeof when, "level %.120s", script_name ? script_name : "(null)"); dump(when);`
#[export_name = "_Z19localize_level_initPKc"]
pub unsafe extern "C" fn localize_level_init(name: *const u8) {
    rs_localize_level_init(name);
    let mut w = [0 as c_char; 160];
    let shown = if name.is_null() { c"(null)".as_ptr().cast() } else { name };
    cfmt::snprintf!(w.as_mut_ptr(), 160, c"level %.120s".as_ptr(), shown);
    dump(w.as_ptr());
}

/// `void localize_init() { rs_localize_init(); dump("init"); }`
#[export_name = "_Z13localize_initv"]
pub unsafe extern "C" fn localize_init() {
    rs_localize_init();
    dump(c"init".as_ptr());
}
