//! experimental/exp_config.cpp: summonerfix.ini next to the exe and experimental.log. The public exp_log is variadic and stays in
//! the glue (Rust cannot define one); it formats the line and hands it to `rs_ft_log_line` here when the Rust host runs.
use super::sys::*;
use super::host_cpp;
use core::ffi::{c_char, c_int};

static mut INI_PATH: [c_char; MAX_PATH] = [0; MAX_PATH];
static mut LOG_ENABLED: c_int = -1;
static mut LOG_PATH: [c_char; MAX_PATH] = [0; MAX_PATH];

/// exp_path: "<exe folder>\<name>" into out (n bytes).
unsafe fn exp_path(name: *const c_char, out: *mut c_char, n: usize) {
    if GetModuleFileNameA(core::ptr::null_mut(), out, n as u32) == 0 {
        *out = 0;
    }
    *out.add(n - 1) = 0;
    let slash = strrchr(out, b'\\' as c_int);
    if !slash.is_null() {
        *slash.add(1) = 0;
    } else {
        *out = 0;
    }
    if (strlen(out) + strlen(name)) < n {
        strcat(out, name);
    }
}

unsafe fn exp_ini() -> *const c_char {
    let p = &raw mut INI_PATH as *mut c_char;
    if *p == 0 {
        exp_path(cs!("summonerfix.ini"), p, MAX_PATH);
    }
    p
}

/// exp_ini_int's Rust body (the other modules here call it directly).
pub unsafe fn ini_int(section: *const c_char, key: *const c_char, def: c_int) -> c_int {
    GetPrivateProfileIntA(section, key, def, exp_ini()) as c_int
}

/// exp_ini_string's Rust body.
pub unsafe fn ini_string(section: *const c_char, key: *const c_char, def: *const c_char, out: *mut c_char, n: c_int) -> c_int {
    GetPrivateProfileStringA(section, key, def, out, n as u32, exp_ini()) as c_int
}

#[export_name = "_Z11exp_ini_intPKcS0_i"]
pub unsafe extern "C" fn exp_ini_int(section: *const c_char, key: *const c_char, def: c_int) -> c_int {
    if host_cpp() {
        return (ft_cpp.exp_ini_int.unwrap())(section, key, def);
    }
    ini_int(section, key, def)
}

#[export_name = "_Z14exp_ini_stringPKcS0_S0_Pci"]
pub unsafe extern "C" fn exp_ini_string(section: *const c_char, key: *const c_char, def: *const c_char, out: *mut c_char,
                                        n: c_int) -> c_int {
    if host_cpp() {
        return (ft_cpp.exp_ini_string.unwrap())(section, key, def, out, n);
    }
    ini_string(section, key, def, out, n)
}

#[export_name = "_Z14exp_fix_opt_inPKc"]
pub unsafe extern "C" fn exp_fix_opt_in(key: *const c_char) -> c_int {
    if host_cpp() {
        return (ft_cpp.exp_fix_opt_in.unwrap())(key);
    }
    (ini_int(cs!("Fixes"), cs!("Enabled"), 1) != 0 && ini_int(cs!("Fixes"), key, 0) != 0) as c_int
}

/// [Debug] ExperimentalLog (read once, with the log's path).
#[no_mangle]
pub unsafe extern "C" fn rs_ft_log_enabled() -> c_int {
    if LOG_ENABLED < 0 {
        LOG_ENABLED = (ini_int(cs!("Debug"), cs!("ExperimentalLog"), 0) != 0) as c_int;
        exp_path(cs!("experimental.log"), &raw mut LOG_PATH as *mut c_char, MAX_PATH);
    }
    LOG_ENABLED
}

/// One formatted line into experimental.log: "<GetTickCount> <line>\n", the file opened and closed each time (as the C++).
#[no_mangle]
pub unsafe extern "C" fn rs_ft_log_line(line: *const c_char) {
    if rs_ft_log_enabled() == 0 {
        return;
    }
    let f = fopen(&raw const LOG_PATH as *const c_char, cs!("a"));
    if !f.is_null() {
        fprintf!(f, cs!("%lu %s\n"), GetTickCount(), line);
        fclose(f);
    }
}
