//! The standard error manager (jerror.c) and the ERREXIT / WARNMS / TRACEMS macros (jerror.h). Messages go to stderr
//! as in the C (no USE_WINDOWS_MESSAGEBOX); error_exit destroys the object and ends the process with exit code 1.
//! Derived from the Independent JPEG Group's software (notes/jpeg.md).

use super::messages::*;
use super::types::*;
use core::ffi::{c_char, c_int, c_void};

extern "C" {
    fn exit(code: c_int) -> !;
    fn abort() -> !;
    fn fputs(s: *const c_char, f: *mut c_void) -> c_int;
    fn __acrt_iob_func(i: u32) -> *mut c_void;
}

#[repr(transparent)]
pub struct Table([*const c_char; JMSG_LASTMSGCODE as usize]);
unsafe impl Sync for Table {}
const fn table() -> Table {
    let mut t = [core::ptr::null::<c_char>(); JMSG_LASTMSGCODE as usize];
    let mut i = 0;
    while i < t.len() {
        t[i] = MESSAGES[i].as_ptr() as *const c_char;
        i += 1;
    }
    Table(t)
}
/// jpeg_std_message_table.
pub static STD_MESSAGE_TABLE: Table = table();

/// ERREXIT with up to 4 int parameters. error_exit must not return; if a caller's does, the process aborts (the C
/// would run on past the macro: notes/jpeg.md).
pub unsafe fn errexit_n(c: *mut Compress, code: c_int, p: &[c_int]) -> ! {
    let e = (*c).err;
    (*e).msg_code = code;
    for (i, v) in p.iter().enumerate() {
        (*e).msg_parm.i[i] = *v;
    }
    if let Some(f) = (*e).error_exit {
        f(c);
    }
    abort()
}
pub unsafe fn errexit(c: *mut Compress, code: c_int) -> ! {
    errexit_n(c, code, &[])
}
pub unsafe fn errexit1(c: *mut Compress, code: c_int, p1: c_int) -> ! {
    errexit_n(c, code, &[p1])
}
pub unsafe fn errexit2(c: *mut Compress, code: c_int, p1: c_int, p2: c_int) -> ! {
    errexit_n(c, code, &[p1, p2])
}
/// WARNMS.
pub unsafe fn warnms(c: *mut Compress, code: c_int) {
    let e = (*c).err;
    (*e).msg_code = code;
    if let Some(f) = (*e).emit_message {
        f(c, -1);
    }
}
/// TRACEMS (no parameters).
pub unsafe fn tracems(c: *mut Compress, level: c_int, code: c_int) {
    let e = (*c).err;
    (*e).msg_code = code;
    if let Some(f) = (*e).emit_message {
        f(c, level);
    }
}

unsafe extern "C" fn error_exit(c: *mut Compress) {
    if let Some(f) = (*(*c).err).output_message {
        f(c);
    }
    super::api::jpeg_destroy(c);
    exit(1)
}

unsafe extern "C" fn output_message(c: *mut Compress) {
    let mut buffer = [0 as c_char; 200 + 2];
    if let Some(f) = (*(*c).err).format_message {
        f(c, buffer.as_mut_ptr());
    }
    // fprintf(stderr, "%s\n", buffer)
    let n = (0..200).find(|&i| buffer[i] == 0).unwrap_or(200);
    buffer[n] = b'\n' as c_char;
    buffer[n + 1] = 0;
    let stderr = __acrt_iob_func(2);
    fputs(buffer.as_ptr(), stderr);
}

unsafe extern "C" fn emit_message(c: *mut Compress, msg_level: c_int) {
    let err = (*c).err;
    if msg_level < 0 {
        if (*err).num_warnings == 0 || (*err).trace_level >= 3 {
            if let Some(f) = (*err).output_message {
                f(c);
            }
        }
        (*err).num_warnings = (*err).num_warnings.wrapping_add(1);
    } else if (*err).trace_level >= msg_level {
        if let Some(f) = (*err).output_message {
            f(c);
        }
    }
}

/// format_message: the C's sprintf with the message's own format, here the subset jerror.h's strings use
/// (%d %u %x %s with an optional 0 flag and a width).
unsafe extern "C" fn format_message(c: *mut Compress, buffer: *mut c_char) {
    let err = (*c).err;
    let msg_code = (*err).msg_code;
    let mut msgtext: *const c_char = core::ptr::null();
    if msg_code > 0 && msg_code <= (*err).last_jpeg_message {
        msgtext = *(*err).jpeg_message_table.add(msg_code as usize);
    } else if !(*err).addon_message_table.is_null() && msg_code >= (*err).first_addon_message && msg_code <= (*err).last_addon_message {
        msgtext = *(*err).addon_message_table.add((msg_code - (*err).first_addon_message) as usize);
    }
    if msgtext.is_null() {
        (*err).msg_parm.i[0] = msg_code;
        msgtext = *(*err).jpeg_message_table;
    }
    // isstring: the first % is %s
    let mut isstring = false;
    let mut p = msgtext;
    while *p != 0 {
        if *p as u8 == b'%' {
            if *p.add(1) as u8 == b's' {
                isstring = true;
            }
            break;
        }
        p = p.add(1);
    }
    let parm = (*err).msg_parm;
    let mut out = Out { buf: buffer, n: 0 };
    let mut argi = 0usize;
    let mut p = msgtext;
    while *p != 0 {
        let ch = *p as u8;
        p = p.add(1);
        if ch != b'%' {
            out.put(ch);
            continue;
        }
        let mut zero = false;
        let mut width = 0usize;
        if *p as u8 == b'0' {
            zero = true;
            p = p.add(1);
        }
        while (*p as u8).is_ascii_digit() {
            width = width * 10 + (*p as u8 - b'0') as usize;
            p = p.add(1);
        }
        let conv = *p as u8;
        if conv == 0 {
            break;
        }
        p = p.add(1);
        match conv {
            b'%' => out.put(b'%'),
            b's' => {
                let s = parm.s;
                let mut i = 0;
                while i < s.len() && s[i] != 0 {
                    out.put(s[i] as u8);
                    i += 1;
                }
            }
            b'd' | b'u' | b'x' => {
                // an int from the int parameters (a %s message has only the string: the C passes it first)
                let v = if isstring { 0 } else { parm.i[argi.min(7)] };
                argi += 1;
                let mut digits = [0u8; 12];
                let mut nd = 0;
                let (neg, mut mag) = match conv {
                    b'd' if v < 0 => (true, (v as i64).unsigned_abs()),
                    b'd' => (false, v as u64),
                    _ => (false, v as u32 as u64),
                };
                let base = if conv == b'x' { 16 } else { 10 };
                loop {
                    digits[nd] = b"0123456789abcdef"[(mag % base) as usize];
                    nd += 1;
                    mag /= base;
                    if mag == 0 {
                        break;
                    }
                }
                let len = nd + neg as usize;
                if neg && zero {
                    out.put(b'-');
                }
                for _ in len..width.max(len) {
                    out.put(if zero { b'0' } else { b' ' });
                }
                if neg && !zero {
                    out.put(b'-');
                }
                while nd > 0 {
                    nd -= 1;
                    out.put(digits[nd]);
                }
            }
            other => {
                out.put(b'%');
                out.put(other);
            }
        }
    }
    out.end();
}

struct Out {
    buf: *mut c_char,
    n: usize,
}
impl Out {
    unsafe fn put(&mut self, ch: u8) {
        if self.n < 199 {
            *self.buf.add(self.n) = ch as c_char;
            self.n += 1;
        }
    }
    unsafe fn end(&mut self) {
        *self.buf.add(self.n) = 0;
    }
}

unsafe extern "C" fn reset_error_mgr(c: *mut Compress) {
    (*(*c).err).num_warnings = 0;
    (*(*c).err).msg_code = 0;
}

/// jpeg_std_error.
pub unsafe fn std_error(err: *mut ErrorMgr) -> *mut ErrorMgr {
    (*err).error_exit = Some(error_exit);
    (*err).emit_message = Some(emit_message);
    (*err).output_message = Some(output_message);
    (*err).format_message = Some(format_message);
    (*err).reset_error_mgr = Some(reset_error_mgr);
    (*err).trace_level = 0;
    (*err).num_warnings = 0;
    (*err).msg_code = 0;
    (*err).jpeg_message_table = STD_MESSAGE_TABLE.0.as_ptr();
    (*err).last_jpeg_message = JMSG_LASTMSGCODE - 1;
    (*err).addon_message_table = core::ptr::null();
    (*err).first_addon_message = 0;
    (*err).last_addon_message = 0;
    err
}
