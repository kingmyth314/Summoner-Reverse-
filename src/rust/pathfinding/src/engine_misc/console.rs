//! The console tokenizer of vsdk/console.cpp. The tokenizer's state is console.cpp's file statics, reached through
//! `engine_misc_console_statics` (their addresses). execute_command_line (setjmp), process_command (longjmp), the
//! constructor, console_printf (variadic) and the command functions stay C++.
use super::*;

#[repr(C)]
pub struct ConsoleVars {
    pub command_line_cursor: *mut *const u8,
    pub token: *mut u8,
    pub token_write_ptr: *mut *mut u8,
    pub token_type: *mut i32,
    pub char_types: *mut i32,
    pub current_char: *mut i8,
    pub lowercase_token: *mut u8,
    pub char_types_initialized: *mut bool,
    pub console_font: *mut i32,
}
extern "C" {
    fn engine_misc_console_statics(v: *mut ConsoleVars);
}

const TOKEN_END: i32 = 0;
const TOKEN_WORD: i32 = 1;
const TOKEN_QUOTED: i32 = 3;
const CHAR_LETTER: i32 = 0;
const CHAR_QUOTE: i32 = 1;
const CHAR_OTHER: i32 = 2;
const CHAR_END: i32 = 3;
const CHAR_DIGIT: i32 = 4;

static mut VARS: ConsoleVars = ConsoleVars {
    command_line_cursor: core::ptr::null_mut(),
    token: core::ptr::null_mut(),
    token_write_ptr: core::ptr::null_mut(),
    token_type: core::ptr::null_mut(),
    char_types: core::ptr::null_mut(),
    current_char: core::ptr::null_mut(),
    lowercase_token: core::ptr::null_mut(),
    char_types_initialized: core::ptr::null_mut(),
    console_font: core::ptr::null_mut(),
};
#[inline(always)]
unsafe fn vars() -> &'static ConsoleVars {
    let v = &mut *core::ptr::addr_of_mut!(VARS);
    if v.token.is_null() {
        engine_misc_console_statics(v);
    }
    v
}
#[inline(always)]
unsafe fn ctype(v: &ConsoleVars, c: i8) -> i32 {
    *v.char_types.add(c as u8 as usize)
}

unsafe fn get_next_char(v: &ConsoleVars) {
    cnt(C_GET_NEXT_CHAR);
    let cur = *v.command_line_cursor;
    if *cur == 0 {
        *v.current_char = *cur as i8;
    } else {
        *v.current_char = *cur as i8;
        *v.command_line_cursor = cur.add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_set_command_line(line: *mut u8) {
    cnt(C_SET_COMMAND_LINE);
    let v = vars();
    *v.command_line_cursor = line;
    get_next_char(v);
}
#[no_mangle]
pub extern "C" fn rs_engine_misc_print_to_console(_text: *const u8, _flags: i32) {
    unsafe { cnt(C_PRINT_TO_CONSOLE) };
}
unsafe fn skip_whitespace(v: &ConsoleVars) {
    cnt(C_SKIP_WHITESPACE);
    while *v.current_char == b' ' as i8 || *v.current_char == b'\t' as i8 {
        get_next_char(v);
    }
}
unsafe fn make_lowercase_token(v: &ConsoleVars) {
    cnt(C_MAKE_LOWERCASE_TOKEN);
    // strcpy(lowercase_token, token)
    let mut i = 0usize;
    loop {
        let c = *v.token.add(i);
        *v.lowercase_token.add(i) = c;
        if c == 0 {
            break;
        }
        i += 1;
    }
    // A do-while: the first byte is lowered even when it is the NUL, then up to the next NUL.
    let mut p = v.lowercase_token;
    loop {
        let c = *p as i8;
        *p = if c >= b'A' as i8 && c <= b'Z' as i8 { (c as i32 + (b'a' - b'A') as i32) as u8 } else { c as u8 };
        p = p.add(1);
        if *p == 0 {
            break;
        }
    }
}
unsafe fn read_word(v: &ConsoleVars) {
    cnt(C_READ_WORD);
    while ctype(v, *v.current_char) == CHAR_LETTER || ctype(v, *v.current_char) == CHAR_DIGIT {
        let p = *v.token_write_ptr;
        *p = *v.current_char as u8;
        *v.token_write_ptr = p.add(1);
        get_next_char(v);
    }
    *v.token_type = TOKEN_WORD;
    **v.token_write_ptr = 0;
}
unsafe fn read_quoted_string(v: &ConsoleVars) {
    cnt(C_READ_QUOTED_STRING);
    let p = *v.token_write_ptr;
    *p = b'"';
    *v.token_write_ptr = p.add(1);
    get_next_char(v);
    while *v.current_char != b'"' as i8 && *v.current_char != 0 {
        let p = *v.token_write_ptr;
        *p = *v.current_char as u8;
        *v.token_write_ptr = p.add(1);
        get_next_char(v);
    }
    get_next_char(v);
    *v.token_type = TOKEN_QUOTED;
    let p = *v.token_write_ptr;
    *p = b'"';
    *v.token_write_ptr = p.add(1);
    *p.add(1) = 0;
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_get_token() {
    cnt(C_GET_TOKEN);
    let v = vars();
    skip_whitespace(v);
    *v.token_write_ptr = v.token;
    *v.token = 0;
    match ctype(v, *v.current_char) {
        CHAR_QUOTE => read_quoted_string(v),
        CHAR_END => *v.token_type = TOKEN_END,
        CHAR_LETTER | CHAR_DIGIT => read_word(v),
        _ => {
            let p = *v.token_write_ptr;
            *p = *v.current_char as u8;
            *v.token_write_ptr = p.add(1);
            *p.add(1) = 0;
            get_next_char(v);
            *v.token_type = TOKEN_WORD;
        }
    }
    make_lowercase_token(v);
}

unsafe fn build_char_types(v: &ConsoleVars) {
    cnt(C_BUILD_CHAR_TYPES);
    let t = v.char_types;
    for i in 0..256usize {
        *t.add(i) = CHAR_OTHER;
    }
    for i in b'0'..=b'9' {
        *t.add(i as usize) = CHAR_DIGIT;
    }
    for i in b'A'..=b'Z' {
        *t.add(i as usize) = CHAR_LETTER;
    }
    for i in b'a'..=b'z' {
        *t.add(i as usize) = CHAR_LETTER;
    }
    *t.add(b'.' as usize) = CHAR_DIGIT;
    *t.add(b'-' as usize) = CHAR_DIGIT;
    *t.add(b'+' as usize) = CHAR_DIGIT;
    *t.add(b'_' as usize) = CHAR_LETTER;
    *t.add(b'"' as usize) = CHAR_QUOTE;
    *t = CHAR_END;
    *t.add(b':' as usize) = CHAR_LETTER;
    *t.add(b'\\' as usize) = CHAR_LETTER;
    *t.add(b'$' as usize) = CHAR_LETTER;
    *v.current_char = 0;
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_init_char_types(_arg: i32) {
    cnt(C_INIT_CHAR_TYPES);
    let v = vars();
    if *v.char_types_initialized {
        return;
    }
    build_char_types(v);
}
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_console_set_font(font: i32) {
    cnt(C_CONSOLE_SET_FONT);
    *vars().console_font = font;
}

/// load_script: "<install dir>\<name cut at its first '.'>.vcs", executed line by line.
#[no_mangle]
pub unsafe extern "C" fn rs_engine_misc_load_script(name: *const u8) {
    cnt(C_LOAD_SCRIPT);
    let mut line = [0u8; 256];
    let mut path = [0u8; 1024];
    let pa = path.as_mut_ptr();
    engine_misc_cb_file_get_full_dir(0, pa);
    let pc = pa as *mut c_char;
    strcat(pc, b"\\\0".as_ptr() as *const c_char);
    strcat(pc, name as *const c_char);
    let p = strchr(pc, b'.' as i32);
    if !p.is_null() {
        *p = 0;
    }
    strcat(pc, b".vcs\0".as_ptr() as *const c_char);
    let lf = engine_misc_cb_linefile_open(pa, 0x1000);
    let sb = engine_misc_cb_string_buffer() as *mut c_char;
    if lf.is_null() {
        sprintf!(sb, b"Couldn't find a script file '%s'\n\0".as_ptr() as *const c_char, pc);
        cnt(C_PRINT_TO_CONSOLE);
        return;
    }
    sprintf!(sb, b"Executing script file '%s'...\n\0".as_ptr() as *const c_char, pc);
    cnt(C_PRINT_TO_CONSOLE);
    let mut line_no: i32 = 1;
    let mut in_comment = false;
    let l = line.as_mut_ptr();
    while engine_misc_cb_linefile_read_line(lf, l, 256) != 0 {
        engine_misc_cb_trim_whitespace(l, l, -1);
        if line[0] == b'/' && line[1] == b'/' {
            continue;
        }
        if !strstr(l as *const c_char, b"/*\0".as_ptr() as *const c_char).is_null() && !in_comment {
            in_comment = true;
            continue;
        }
        if !strstr(l as *const c_char, b"*/\0".as_ptr() as *const c_char).is_null() && in_comment {
            in_comment = false;
            continue;
        }
        if in_comment {
            continue;
        }
        if strlen(l as *const c_char) != 0 && engine_misc_cb_execute_command_line(l) != 0 {
            sprintf!(sb, b"Error processing script line %d: '%s'\n\0".as_ptr() as *const c_char, line_no, l);
            cnt(C_PRINT_TO_CONSOLE);
        }
        line_no += 1;
    }
    engine_misc_cb_linefile_close_delete(lf);
}
