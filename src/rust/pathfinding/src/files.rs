//! Round 7 of the parallel Rust port (2026-12-16): the module `files`. The packfile layer
//! (vsdk/file_packfile.cpp), the line file (vsdk/unnamed_linefile_0x558340.cpp), the CRC (vsdk/unnamed_crc32_0x5520d0.cpp),
//! the string pools (vsdk/stringpool.cpp), the command line (vsdk/cmdline.cpp), the engine's registry layer
//! (vsdk/registry.cpp), the disc search (game/summoner_cd.cpp) and the build stamp (vsdk/unnamed_build_stamp_0x52f450.cpp).
//! Notes: src/rust/notes/files.md. Glue: src/decomp/modern/rust_files.cpp; header engine/rust/files_rust.h.
//!
//! Every call that reads or changes the world (a file, the registry, the OS, the clock, the heap, the screen) goes
//! through the glue's `files_w_*` shims, so `--rust-check` can record the C++'s calls and replay them here (the notes,
//! "Check mode"). Calls into other units go through `files_cb_*`. The data stays C++'s (#[repr(C)] mirrors below,
//! with the layout asserts in files_rust.h). Where the original overflows a fixed buffer, the Rust uses a larger one
//! and counts the event (`E_OVERFLOW`, `E_MSG_OVERFLOW`, `E_NAME60`); where it reads or writes past an array through
//! a computed index, the Rust does the same through raw pointers (the brief: keep the C++ behaviour where possible).

// ---- Counter slots (the order of files_rust.h's FF_* enum) ------------------------------------------------------------
pub const C_PACKFILE_INIT: usize = 0;
pub const C_PACKFILE_RELEASE_STRING_POOL: usize = 1;
pub const C_PACKFILE_LOOKUP_INSERT: usize = 2;
pub const C_PACKFILE_CHECK_HEADER: usize = 3;
pub const C_PACKFILE_READ_DIRECTORY: usize = 4;
pub const C_PACKFILE_HASH: usize = 5;
pub const C_PACKFILE_ASSIGN_OFFSETS: usize = 6;
pub const C_PACKFILE_ALLOC_DIRECTORY: usize = 7;
pub const C_PACKFILE_LOAD_CD: usize = 8;
pub const C_PACKFILE_LOAD_HDD: usize = 9;
pub const C_PACKFILE_ADD: usize = 10;
pub const C_PACKFILE_FIND_PACKFILE: usize = 11;
pub const C_PACKFILE_FIND: usize = 12;
pub const C_PACKFILE_FOPEN: usize = 13;
pub const C_PACKFILE_FCLOSE: usize = 14;
pub const C_PACKFILE_FSEEK: usize = 15;
pub const C_PACKFILE_FREAD: usize = 16;
pub const C_PACKFILE_FSTATUS: usize = 17;
pub const C_PACKFILE_READ_WHOLE_FILE: usize = 18;
pub const C_PACKFILE_FIND_IN_PACKFILE: usize = 19;
pub const C_CRC_INIT_TABLE: usize = 20;
pub const C_CRC_INIT: usize = 21;
pub const C_CRC_UPDATE: usize = 22;
pub const C_CRC_GET: usize = 23;
pub const C_SP_INIT: usize = 24;
pub const C_SP_ALLOCATE: usize = 25;
pub const C_SP_RESET: usize = 26;
pub const C_SP_RELEASE: usize = 27;
pub const C_SP_GETLENGTH: usize = 28;
pub const C_SP_ADD: usize = 29;
pub const C_SP_ADDUNIQUE: usize = 30;
pub const C_SP_ADDQUOTED: usize = 31;
pub const C_SP_ADDUNIQUEQUOTED: usize = 32;
pub const C_SP_SETLENGTH: usize = 33;
pub const C_CMDLINE_INIT: usize = 34;
pub const C_CMDLINE_FREE: usize = 35;
pub const C_CMDLINE_PARSE: usize = 36;
pub const C_CMDLINE_SPLIT: usize = 37;
pub const C_CMDLINE_MATCH_PARAMS: usize = 38;
pub const C_CMDLINE_TAKE_ARGUMENT: usize = 39;
pub const C_CMDLINE_CHECK_UNKNOWN: usize = 40;
pub const C_CLP_FREE_ARG: usize = 41;
pub const C_CLP_FOUND: usize = 42;
pub const C_CLP_GET_ARG_INT: usize = 43;
pub const C_REG_WRITE: usize = 44;
pub const C_REG_RESOLVE_KEY: usize = 45;
pub const C_REG_HKEY_FROM_STRING: usize = 46;
pub const C_REG_READ: usize = 47;
pub const C_REG_SET_APP_KEY: usize = 48;
pub const C_REG_READ_STRING_NODEFAULT: usize = 49;
pub const C_REG_READ_STRING: usize = 50;
pub const C_REG_WRITE_STRING: usize = 51;
pub const C_REG_READ_DWORD: usize = 52;
pub const C_REG_WRITE_DWORD: usize = 53;
pub const C_CD_FIND_DRIVE: usize = 54;
pub const C_CD_SELECT_DRIVE: usize = 55;
pub const C_CD_SET_ROOT: usize = 56;
pub const C_CD_HAS_LEVEL_DATA: usize = 57;
pub const C_CDCHECK: usize = 58;
pub const C_CD_PROMPT_DISC2: usize = 59;
pub const C_BUILD_STAMP_CHECK: usize = 60;
pub const C_BUILD_STAMP_GET_NAME: usize = 61;
pub const C_LF_OPEN_READ: usize = 62;
pub const C_LF_OPEN_WRITE: usize = 63;
pub const C_LF_DETECT_EOL: usize = 64;
pub const C_LF_FILL_BUFFER: usize = 65;
pub const C_LF_CLOSE: usize = 66;
pub const C_LF_READ_LINE: usize = 67;
pub const C_LF_WRITE: usize = 68;
pub const C_LF_FLUSH: usize = 69;
pub const C_LINEFILE_OPEN: usize = 70;
pub const C_COUNT: usize = 71;
/// Events: a 60-byte directory name with no terminator; a fixed buffer of the original that would overflow; a dropped
/// message that would overflow its buffer.
pub const E_NAME60: usize = 71;
pub const E_OVERFLOW: usize = 72;
pub const E_MSG_OVERFLOW: usize = 73;
pub const E_COUNT: usize = 74;

rs_counters!(rs_files_counters, FilesCounters, E_COUNT);

/// The planted-fault switch (acceptance negative control, set by the glue under `--define FILES_PLANT_FAULT`).
#[no_mangle]
pub static mut rs_files_plant_fault: i32 = 0;

// ---- Pure pieces (also run by `cargo test`) -------------------------------------------------------------------------

/// The CRT's `tolower` in the C locale (the game never calls setlocale): only 'A'..'Z' change; other values,
/// negative ones included, come back unchanged.
#[inline(always)]
pub fn tolower_c(c: i32) -> i32 {
    if (b'A' as i32..=b'Z' as i32).contains(&c) {
        c + 32
    } else {
        c
    }
}

/// One step of packfile_hash: `h = _rotl(h, 5) ^ c` with c the (signed) char of tolower's result.
#[inline(always)]
pub fn hash_step(h: u32, ch: u8) -> u32 {
    let c = tolower_c(ch as i8 as i32) as u8 as i8 as i32;
    h.rotate_left(5) ^ (c as u32)
}

/// packfile_hash over a byte string (no terminator in the slice): abs() of the int, i32::MIN staying i32::MIN.
pub fn hash_bytes(s: &[u8]) -> i32 {
    let mut h = 0u32;
    for &c in s {
        h = hash_step(h, c);
    }
    (h as i32).wrapping_abs()
}

/// One entry of the CRC table (polynomial 0xedb88320, reflected).
pub fn crc_entry(i: u32) -> u32 {
    let mut v = i;
    for _ in 0..8 {
        v = if v & 1 != 0 { (v >> 1) ^ 0xedb8_8320 } else { v >> 1 };
    }
    v
}

/// The build stamp's checksum over the name's bytes (signed chars, a rotate right by one per character).
pub fn stamp_sum(name: &[u8]) -> i32 {
    let mut sum: i32 = 0;
    for &c in name {
        sum = sum.wrapping_add(c as i8 as i32);
        let carry = sum & 1 != 0;
        sum >>= 1;
        if carry {
            sum |= i32::MIN;
        }
    }
    sum | i32::MIN
}

/// UCRT's atoi: white space, a sign, digits; saturates at i32::MAX / i32::MIN.
pub fn atoi_bytes(s: &[u8]) -> i32 {
    let mut i = 0;
    while i < s.len() && (s[i] == b' ' || (9..=13).contains(&s[i])) {
        i += 1;
    }
    let mut neg = false;
    if i < s.len() && (s[i] == b'-' || s[i] == b'+') {
        neg = s[i] == b'-';
        i += 1;
    }
    let mut v: i64 = 0;
    let mut over = false;
    while i < s.len() && s[i].is_ascii_digit() {
        if !over {
            v = v * 10 + (s[i] - b'0') as i64;
            if v > 0x8000_0000 {
                over = true;
            }
        }
        i += 1;
    }
    if neg {
        if over || v > 0x8000_0000 {
            i32::MIN
        } else {
            (-v) as i32
        }
    } else if over || v > 0x7fff_ffff {
        i32::MAX
    } else {
        v as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hash_known() {
        assert_eq!(hash_bytes(b""), 0);
        assert_eq!(hash_bytes(b"A"), hash_bytes(b"a"));
        assert_eq!(hash_bytes(b"a"), 0x61);
        assert_eq!(hash_bytes(b"ab"), ((0x61u32 << 5) ^ 0x62) as i32);
        // a high byte is sign-extended before the xor
        assert_eq!(hash_bytes(&[0x80]), (0xffff_ff80u32 as i32).wrapping_abs());
    }
    #[test]
    fn crc_table() {
        assert_eq!(crc_entry(0), 0);
        assert_eq!(crc_entry(1), 0x7707_3096);
        assert_eq!(crc_entry(255), 0x2d02_ef8d);
    }
    #[test]
    fn atoi_cases() {
        assert_eq!(atoi_bytes(b"  -12x"), -12);
        assert_eq!(atoi_bytes(b"99999999999"), i32::MAX);
        assert_eq!(atoi_bytes(b"-99999999999"), i32::MIN);
        assert_eq!(atoi_bytes(b"+7"), 7);
        assert_eq!(atoi_bytes(b""), 0);
    }
    #[test]
    fn stamp() {
        assert!(stamp_sum(b"") == i32::MIN);
        assert_ne!(stamp_sum(b"ab"), stamp_sum(b"ba"));
    }
}

#[cfg(not(test))]
pub use game::*;

// The game side: the C++ data and the glue's shims (not linked by cargo test).
#[cfg(not(test))]
mod game {
    use super::*;
    use core::ffi::{c_char, c_int, c_long, c_void};
    use core::ptr::{addr_of_mut, null, null_mut};

    /// files_w_printf with its text formatted here (glue::cfmt, at most 1,023 bytes as the glue) and handed over with "%s".
    macro_rules! packfile_log {
        ($fmt:expr $(, $a:expr)* $(,)?) => {{
            let mut b = [0 as c_char; 1024];
            crate::glue::cfmt::snprintf_ms!(b.as_mut_ptr(), 1023, $fmt.as_ptr() as *const c_char $(, $a)*);
            files_w_printf(b"%s\0".as_ptr(), b.as_ptr());
        }};
    }

    type FILE = c_void;
    type HKEY = *mut c_void;

    pub const MAX_PACKFILES: usize = 16;
    pub const MAX_PACKFILE_FILES: usize = 0x34bc;
    pub const LOOKUP_SIZE: i32 = 0x50e9;
    pub const SECTOR: i32 = 0x800;
    pub const SIGNATURE: u32 = 0x5189_0ace;
    pub const MAX_CMDLINE_ARGS: usize = 50;

    #[repr(C)]
    pub struct PackfileEntry {
        pub hash: i32,
        pub name: *mut u8,
        pub sector: i32,
        pub size: u32,
        pub packfile: *mut Packfile,
        pub hdd_file: *mut FILE,
        pub cd_file: *mut FILE,
    }
    #[repr(C)]
    pub struct Packfile {
        pub name: [u8; 32],
        pub flags: i32,
        pub unk24: i32,
        pub num_files: i32,
        pub entries: *mut PackfileEntry,
        pub file_size: i32,
    }
    #[repr(C)]
    pub struct PackfileLookup {
        pub hash: i32,
        pub entry: *mut PackfileEntry,
    }
    #[repr(C)]
    pub struct PackfileHeader {
        pub signature: u32,
        pub version: u32,
        pub num_files: i32,
        pub file_size: i32,
    }
    #[repr(C)]
    pub struct StringPool {
        pub pool: *mut u8,
        pub allocated: bool,
        pub max_length: i32,
        pub length: i32,
        pub count: i32,
    }
    #[repr(C)]
    pub struct CmdLineParam {
        pub next: *mut CmdLineParam,
        pub prev: *mut CmdLineParam,
        pub name: *const u8,
        pub help: *const u8,
        pub arg: *mut u8,
        pub name_found: bool,
        pub has_argument: bool,
    }
    #[repr(C)]
    pub struct CmdArg {
        pub arg: *mut u8,
        pub is_done: bool,
    }
    #[repr(C)]
    pub struct LineFile {
        pub fp: *mut FILE,
        pub buffer: *mut u8,
        pub end: *mut u8,
        pub cur: *mut u8,
        pub count: i32,
        pub buffer_size: i32,
        pub flags: u32,
    }
    #[repr(C)]
    pub struct Crc32 {
        pub value: u32,
    }
    const _: () = {
        assert!(core::mem::size_of::<PackfileEntry>() == 48);
        assert!(core::mem::size_of::<Packfile>() == 64);
        assert!(core::mem::size_of::<PackfileLookup>() == 16);
        assert!(core::mem::size_of::<PackfileHeader>() == 16);
        assert!(core::mem::size_of::<StringPool>() == 24);
        assert!(core::mem::size_of::<CmdLineParam>() == 48);
        assert!(core::mem::size_of::<CmdArg>() == 16);
        assert!(core::mem::size_of::<LineFile>() == 48);
        assert!(core::mem::size_of::<Crc32>() == 4);
    };

    pub const LINEFILE_EOF: u32 = 0x1;
    pub const LINEFILE_READ: u32 = 0x2;
    pub const LINEFILE_EOL_MASK: u32 = 0xc;
    pub const LINEFILE_EOL_LF: u32 = 0x4;
    pub const LINEFILE_EOL_CR: u32 = 0x8;
    pub const LINEFILE_EOL_ANY: u32 = 0xc;

    extern "C" {
        // the units' data (C++ globals: not mangled)
        static mut Packfile_lookup: [PackfileLookup; 0x50e9];
        static mut packfile_entries: [PackfileEntry; 0x34bc];
        static mut Packfiles: [Packfile; 16];
        static mut packfile_num_entries: i32;
        static mut Num_packfiles: i32;
        static mut packfile_initialized: i32;
        static mut packfile_string_pool: StringPool;
        static mut crc32_table: [u32; 256];
        static mut crc32_table_inited: bool;
        static mut cmdline_args: [CmdArg; 50];
        static mut cmdline_num_args: i32;
        static files_cmdline_head: *mut CmdLineParam;
        static mut os_registry_app_key: [u8; 256];
        static mut os_registry_app_key_set: bool;
        static mut cd_root: [u8; 64];
        static mut build_stamp_checksum: i32;
        static mut build_stamp_expiry: i32;
        static mut build_stamp_name: [u8; 72];
        static mut LineFile_eol: *const u8;

        // the world (modern/rust_files.cpp)
        #[cfg_attr(feature = "retired_files", link_name = "fopen")] fn files_w_fopen(path: *const u8, mode: *const u8) -> *mut FILE;
        #[cfg_attr(feature = "retired_files", link_name = "fclose")] fn files_w_fclose(fp: *mut FILE) -> c_int;
        #[cfg_attr(feature = "retired_files", link_name = "fread")] fn files_w_fread(buf: *mut c_void, size: usize, count: usize, fp: *mut FILE) -> usize;
        #[cfg_attr(feature = "retired_files", link_name = "fwrite")] fn files_w_fwrite(buf: *const c_void, size: usize, count: usize, fp: *mut FILE) -> usize;
        #[cfg_attr(feature = "retired_files", link_name = "fseek")] fn files_w_fseek(fp: *mut FILE, off: c_long, origin: c_int) -> c_int;
        #[cfg_attr(feature = "retired_files", link_name = "setvbuf")] fn files_w_setvbuf(fp: *mut FILE, buf: *mut u8, mode: c_int, size: usize) -> c_int;
        #[cfg_attr(feature = "retired_files", link_name = "fflush")] fn files_w_fflush(fp: *mut FILE) -> c_int;
        fn files_w_printf(fmt: *const u8, ...) -> c_int;
        #[cfg_attr(feature = "retired_files", link_name = "rs_mem_time_timer_get")] fn files_w_timer_get(scale: c_int) -> c_int;
        #[cfg_attr(feature = "retired_files", link_name = "_time64")] fn files_w_time(t: *mut i64) -> i64;
        #[cfg_attr(feature = "retired_files", link_name = "GetCommandLineA")] fn files_w_GetCommandLineA() -> *mut u8;
        #[cfg_attr(feature = "retired_files", link_name = "atexit")] fn files_w_atexit(f: unsafe extern "C" fn()) -> c_int;
        #[cfg_attr(feature = "retired_files", link_name = "_Znay")] fn files_w_new_chars(n: usize) -> *mut u8;
        fn files_w_delete_chars(p: *mut u8, array_form: c_int);
        fn files_w_linefile_new() -> *mut LineFile;
        fn files_w_linefile_delete(f: *mut LineFile);
        #[cfg_attr(feature = "retired_files", link_name = "rs_allocators_allocate_in_commonblock")] fn files_w_allocate_in_commonblock(size: c_int) -> *mut u8;
        #[cfg_attr(feature = "retired_files", link_name = "rs_allocators_deallocate_from_commonblock")] fn files_w_deallocate_from_commonblock(p: *mut u8);
        #[cfg_attr(feature = "retired_files", link_name = "_Z20modern_RegOpenKeyExAP6HKEY__PKcmmPS0_")] fn files_w_RegOpenKeyExA(h: HKEY, sub: *const u8, opt: u32, sam: u32, out: *mut HKEY) -> i32;
        #[cfg_attr(feature = "retired_files", link_name = "_Z22modern_RegCreateKeyExAP6HKEY__PKcmPcmmP20_SECURITY_ATTRIBUTESPS0_Pm")] fn files_w_RegCreateKeyExA(h: HKEY, sub: *const u8, res: u32, cls: *mut u8, opt: u32, sam: u32, sa: *mut c_void,
                                   out: *mut HKEY, disp: *mut u32) -> i32;
        #[cfg_attr(feature = "retired_files", link_name = "_Z23modern_RegQueryValueExAP6HKEY__PKcPmS3_PhS3_")] fn files_w_RegQueryValueExA(h: HKEY, name: *const u8, reserved: *mut u32, ty: *mut u32, data: *mut u8,
                                    cb: *mut u32) -> i32;
        #[cfg_attr(feature = "retired_files", link_name = "_Z21modern_RegSetValueExAP6HKEY__PKcmmPKhm")] fn files_w_RegSetValueExA(h: HKEY, name: *const u8, reserved: u32, ty: u32, data: *const u8, cb: u32) -> i32;
        #[cfg_attr(feature = "retired_files", link_name = "_Z18modern_RegCloseKeyP6HKEY__")] fn files_w_RegCloseKey(h: HKEY) -> i32;
        #[cfg_attr(feature = "retired_files", link_name = "GetCurrentDirectoryA")] fn files_w_GetCurrentDirectoryA(n: u32, buf: *mut u8) -> u32;
        #[cfg_attr(feature = "retired_files", link_name = "SetCurrentDirectoryA")] fn files_w_SetCurrentDirectoryA(path: *const u8) -> i32;
        #[cfg_attr(feature = "retired_files", link_name = "GetDriveTypeA")] fn files_w_GetDriveTypeA(root: *const u8) -> u32;
        #[cfg_attr(feature = "retired_files", link_name = "GetVolumeInformationA")] fn files_w_GetVolumeInformationA(root: *const u8, label: *mut u8, n: u32, serial: *mut u32, maxlen: *mut u32,
                                         flags: *mut u32, fs: *mut u8, fsn: u32) -> i32;
        #[cfg_attr(feature = "retired_files", link_name = "_findfirst64i32")] fn files_w_findfirst(path: *const u8, fd: *mut c_void) -> isize;
        #[cfg_attr(feature = "retired_files", link_name = "_findclose")] fn files_w_findclose(h: isize) -> c_int;
        #[cfg_attr(feature = "retired_files", link_name = "MessageBoxA")] fn files_w_MessageBoxA(w: *mut c_void, text: *const c_char, caption: *const c_char, ty: u32) -> c_int;
        #[cfg_attr(feature = "retired_files", link_name = "exit")] fn files_w_exit(code: c_int);
        #[cfg_attr(feature = "retired_files", link_name = "rs_input_os_os_poll")] fn files_w_os_poll();
        #[cfg_attr(feature = "retired_files", link_name = "rs_input_os_timer_wait")] fn files_w_timer_wait(ms: c_int);
        #[cfg_attr(feature = "retired_files", link_name = "rs_input_os_key_inkey")] fn files_w_key_inkey() -> c_int;
        #[cfg_attr(feature = "retired_files", link_name = "rs_gr2d_get_string_size")] fn files_w_gr_get_string_size(w: *mut c_int, h: *mut c_int, text: *const c_char, len: c_int, font: c_int);
        #[cfg_attr(feature = "retired_files", link_name = "rs_gr2d_screen_width")] fn files_w_gr_screen_width() -> c_int;
        #[cfg_attr(feature = "retired_files", link_name = "rs_gr2d_screen_height")] fn files_w_gr_screen_height() -> c_int;
        #[cfg_attr(feature = "retired_files", link_name = "rs_gr2d_clear")] fn files_w_gr_clear();
        #[cfg_attr(feature = "retired_files", link_name = "rs_ui_core_ui_draw_text_box")] fn files_w_ui_draw_text_box(x: c_int, y: c_int, w: c_int, h: c_int);
        fn files_w_gr_string(x: c_int, y: c_int, text: *const c_char, len: c_int);
        #[cfg_attr(feature = "retired_files", link_name = "rs_gr2d_flip")] fn files_w_gr_flip();
        #[cfg_attr(feature = "retired_files", link_name = "rs_mem_time_DebugError")] fn files_w_debug_error(file: *const u8, line: c_int, msg: *const u8);

        // other units
        #[cfg_attr(feature = "retired_files", link_name = "rs_vfile_file_get_filename")] fn files_cb_file_get_filename(out: *mut u8, path: *const u8);
        #[cfg_attr(feature = "retired_files", link_name = "rs_vfile_file_set_cd_root")] fn files_cb_file_set_cd_root(path: *const u8);
        #[cfg_attr(feature = "retired_files", link_name = "rs_vfile_file_get_full_dir")] fn files_cb_file_get_full_dir(path_id: c_int, out: *mut u8) -> *mut u8;
        #[cfg_attr(feature = "retired_files", link_name = "rs_parse_strings_ParseString")] fn files_cb_parse_string(tf: *mut c_void, dest: *mut u8, size: c_int, open: c_char, close: c_char) -> c_int;
        fn files_cb_xstr(id: c_int) -> *const c_char;
        fn files_cb_install_path() -> *const u8;
        fn files_cb_cd_root_path() -> *const u8;
        fn files_cb_path_models_levels_copy() -> c_int;
        #[cfg_attr(feature = "retired_files", link_name = "rs_files_cmdline_free")] fn files_cb_cmdline_free_public();
    }

    // ---- C strings over raw pointers (the C++'s, unbounded as in the CRT) ------------------------------------------------

    #[inline]
    unsafe fn strlen(p: *const u8) -> usize {
        let mut n = 0;
        while *p.add(n) != 0 {
            n += 1;
        }
        n
    }
    #[inline]
    unsafe fn strcpy(d: *mut u8, s: *const u8) {
        let n = strlen(s);
        core::ptr::copy(s, d, n + 1);
    }
    #[inline]
    unsafe fn strcat(d: *mut u8, s: *const u8) {
        strcpy(d.add(strlen(d)), s);
    }
    /// _stricmp(a, b) == 0 in the C locale.
    unsafe fn stricmp_eq(a: *const u8, b: *const u8) -> bool {
        let mut i = 0;
        loop {
            let x = *a.add(i);
            let y = *b.add(i);
            if tolower_c(x as i32) != tolower_c(y as i32) {
                return false;
            }
            if x == 0 {
                return true;
            }
            i += 1;
        }
    }
    unsafe fn strchr(s: *const u8, c: u8) -> *const u8 {
        let mut p = s;
        loop {
            if *p == c {
                return p;
            }
            if *p == 0 {
                return null();
            }
            p = p.add(1);
        }
    }
    unsafe fn strrchr(s: *const u8, c: u8) -> *const u8 {
        let mut r = null();
        let mut p = s;
        loop {
            if *p == c {
                r = p;
            }
            if *p == 0 {
                return r;
            }
            p = p.add(1);
        }
    }
    unsafe fn memchr(p: *const u8, c: u8, n: usize) -> *mut u8 {
        let mut i = 0;
        while i < n {
            if *p.add(i) == c {
                return p.add(i) as *mut u8;
            }
            i += 1;
        }
        null_mut()
    }
    /// Copies a literal (with its terminator) into a buffer.
    unsafe fn put(d: *mut u8, s: &[u8]) {
        core::ptr::copy_nonoverlapping(s.as_ptr(), d, s.len());
    }
    /// `sprintf(path, "%s%s", a, b)` into a buffer of `cap` bytes of the original; the Rust's buffer is larger, and an
    /// overflow of the original's is counted.
    unsafe fn cat2(out: *mut u8, cap: usize, a: *const u8, b: *const u8) {
        strcpy(out, a);
        strcat(out, b);
        if strlen(out) >= cap {
            count(E_OVERFLOW);
        }
    }
    #[inline]
    unsafe fn error(file: &[u8], line: c_int, msg: *const u8) -> ! {
        loop {
            files_w_debug_error(file.as_ptr(), line, msg);
        }
    }

    // ---- file_packfile.cpp --------------------------------------------------------------------------------------------

    const FILE_PACKFILE_CPP: &[u8] = b"D:\\projects\\Summoner\\pccode\\vsdk\\vfile\\packfile\\file_packfile.cpp\0";

    #[inline]
    unsafe fn lookup(slot: i32) -> *mut PackfileLookup {
        (addr_of_mut!(Packfile_lookup) as *mut PackfileLookup).offset(slot as isize)
    }
    #[inline]
    unsafe fn pool() -> *mut StringPool {
        addr_of_mut!(packfile_string_pool)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_packfile_init() {
        count(C_PACKFILE_INIT);
        Num_packfiles = 0;
        packfile_num_entries = 0;
        for i in 0..LOOKUP_SIZE {
            (*lookup(i)).hash = -1;
            (*lookup(i)).entry = null_mut();
        }
        rs_files_sp_allocate(pool(), 0x40000);
        let start = files_w_timer_get(1000);
        for name in [&b"tables.vpp\0"[..], b"summoner.vpp\0", b"chars.vpp\0", b"items.vpp\0", b"effects.vpp\0", b"music.vpp\0",
                     b"sounds.vpp\0", b"cutscene.vpp\0"] {
            rs_files_packfile_add(name.as_ptr());
        }
        let elapsed = files_w_timer_get(1000).wrapping_sub(start);
        // (float)elapsed * 0.001f: the product in double, rounded to float at the argument, promoted for printf.
        let t = ((elapsed as f32) as f64 * (0.001f32 as f64)) as f32;
        packfile_log!(b"TOTAL PACKFILE LOAD TIME : %.2f\n\0", t as f64);
        packfile_log!(b"Packfile static alloc : %d\n\0",
                       core::mem::size_of::<[PackfileEntry; MAX_PACKFILE_FILES]>() as c_int);
        packfile_log!(b"TOTAL PACKFILE FILES: %d\n\0", packfile_num_entries);
        packfile_initialized = 1;
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_packfile_release_string_pool() {
        count(C_PACKFILE_RELEASE_STRING_POOL);
        if packfile_initialized != 0 {
            rs_files_sp_release(pool());
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_packfile_lookup_insert(entry: *mut PackfileEntry) {
        count(C_PACKFILE_LOOKUP_INSERT);
        let mut slot = (*entry).hash % LOOKUP_SIZE;
        for _ in 0..LOOKUP_SIZE {
            let l = lookup(slot);
            if (*l).hash == -1 {
                (*l).hash = (*entry).hash;
                (*l).entry = entry;
                return;
            }
            slot += 1;
            if slot >= LOOKUP_SIZE {
                slot = 0;
            }
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_packfile_check_header(pf: *mut Packfile, header: *mut PackfileHeader) -> c_int {
        count(C_PACKFILE_CHECK_HEADER);
        (*pf).num_files = (*header).num_files;
        (*pf).file_size = (*header).file_size;
        if (*header).signature != SIGNATURE || (*header).version < 1 {
            return 0;
        }
        (*pf).num_files
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_packfile_read_directory(pf: *mut Packfile, sector: *mut u8, num: c_int,
                                                              index: *mut c_int) -> c_int {
        count(C_PACKFILE_READ_DIRECTORY);
        if num > 0 {
            let mut p = sector;
            for _ in 0..num {
                // the original's name is a 60-byte local with no room for a terminator
                let mut name = [0u8; 61];
                core::ptr::copy_nonoverlapping(p, name.as_mut_ptr(), 60);
                if !name[..60].contains(&0) {
                    count(E_NAME60);
                }
                p = p.add(60);
                let size = core::ptr::read_unaligned(p as *const u32);
                p = p.add(4);
                let e = (*pf).entries.offset(*index as isize);
                (*e).hash = rs_files_packfile_hash(name.as_ptr());
                (*e).name = rs_files_sp_add(pool(), name.as_ptr());
                (*e).size = size;
                (*e).packfile = pf;
                (*e).hdd_file = null_mut();
                rs_files_packfile_lookup_insert(e);
                *index += 1;
            }
        }
        1
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_packfile_hash(name: *const u8) -> c_int {
        count(C_PACKFILE_HASH);
        if name.is_null() {
            return -1;
        }
        let mut h = 0u32;
        let mut p = name;
        while *p != 0 {
            h = hash_step(h, *p);
            p = p.add(1);
        }
        (h as i32).wrapping_abs()
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_packfile_assign_offsets(pf: *mut Packfile, first_sector: c_int) {
        count(C_PACKFILE_ASSIGN_OFFSETS);
        let mut sector = first_sector;
        let mut i = 0;
        while i < (*pf).num_files {
            let e = (*pf).entries.offset(i as isize);
            (*e).sector = sector;
            (*e).cd_file = null_mut();
            sector = (sector as u32).wrapping_add((*e).size.wrapping_add(SECTOR as u32 - 1) >> 11) as i32;
            i += 1;
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_packfile_alloc_directory(pf: *mut Packfile) -> c_int {
        count(C_PACKFILE_ALLOC_DIRECTORY);
        if (*pf).num_files.wrapping_add(packfile_num_entries) > MAX_PACKFILE_FILES as i32 {
            packfile_log!(b"SIZEOF FILE ENTRY : %d\n\0", core::mem::size_of::<PackfileEntry>() as c_int);
            packfile_log!(b"MAX_PACKFILE_FILES : %d\n\0", MAX_PACKFILE_FILES as c_int);
            packfile_log!(b"TOTAL SIZE FOR ALL PACKFILES : %d\n\0",
                           core::mem::size_of::<[PackfileEntry; MAX_PACKFILE_FILES]>() as c_int);
            error(FILE_PACKFILE_CPP, 423, b"Out of packfile space!\n\0".as_ptr());
        }
        (*pf).entries = (addr_of_mut!(packfile_entries) as *mut PackfileEntry).offset(packfile_num_entries as isize);
        packfile_num_entries = packfile_num_entries.wrapping_add((*pf).num_files);
        (!(*pf).entries.is_null()) as c_int
    }

    /// packfile_load_cd and packfile_load_hdd: the same code over another root.
    unsafe fn load(pf: *mut Packfile, root: *const u8) -> c_int {
        let mut index: c_int = 0;
        let mut path = [0u8; 1024];
        // Settled (files.md): the original's sector buffer is not cleared; a .vpp shorter than one sector leaves it
        // unwritten. Both sides start from zeros under RUST_FILES / SETTLE_UNINIT.
        let mut sector = [0u8; SECTOR as usize];
        cat2(path.as_mut_ptr(), 128, root, (*pf).name.as_ptr());
        let fp = files_w_fopen(path.as_ptr(), b"rb\0".as_ptr());
        if fp.is_null() {
            return 0;
        }
        files_w_fread(sector.as_mut_ptr() as *mut c_void, SECTOR as usize, 1, fp);
        if rs_files_packfile_check_header(pf, sector.as_mut_ptr() as *mut PackfileHeader) == 0 {
            files_w_fclose(fp);
            return 0;
        }
        if rs_files_packfile_alloc_directory(pf) == 0 {
            files_w_fclose(fp);
            return 0;
        }
        let mut remaining = (*pf).num_files;
        let mut sectors = 1;
        while remaining != 0 {
            let n = if remaining > 32 { 32 } else { remaining };
            remaining -= n;
            files_w_fread(sector.as_mut_ptr() as *mut c_void, SECTOR as usize, 1, fp);
            if rs_files_packfile_read_directory(pf, sector.as_mut_ptr(), n, &mut index) == 0 {
                files_w_fclose(fp);
                return 0;
            }
            sectors += 1;
        }
        rs_files_packfile_assign_offsets(pf, sectors);
        files_w_fclose(fp);
        1
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_packfile_load_cd(pf: *mut Packfile) -> c_int {
        count(C_PACKFILE_LOAD_CD);
        load(pf, files_cb_cd_root_path())
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_packfile_load_hdd(pf: *mut Packfile) -> c_int {
        count(C_PACKFILE_LOAD_HDD);
        load(pf, files_cb_install_path())
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_packfile_add(name: *const u8) -> c_int {
        count(C_PACKFILE_ADD);
        let mut path = [0u8; 1024];
        let packs = addr_of_mut!(Packfiles) as *mut Packfile;
        let mut i = 0;
        while i < Num_packfiles {
            if stricmp_eq(name, (*packs.offset(i as isize)).name.as_ptr()) {
                packfile_log!(b"Ignoring packfile (%s) which was already loaded!\n\0", name);
                return 1;
            }
            i += 1;
        }
        let where_;
        cat2(path.as_mut_ptr(), 128, files_cb_install_path(), name);
        let mut fp = files_w_fopen(path.as_ptr(), b"rb\0".as_ptr());
        if !fp.is_null() {
            where_ = 1;
        } else {
            cat2(path.as_mut_ptr(), 128, files_cb_cd_root_path(), name);
            fp = files_w_fopen(path.as_ptr(), b"rb\0".as_ptr());
            if fp.is_null() {
                return 0;
            }
            where_ = 2;
        }
        files_w_fclose(fp);

        if Num_packfiles < MAX_PACKFILES as i32 && !name.is_null() && strlen(name) <= 31 {
            let pf = packs.offset(Num_packfiles as isize);
            Num_packfiles += 1;
            // strncpy(pf->name, name, 31): pads with zeros up to 31; byte 31 untouched
            let mut ended = false;
            for k in 0..31 {
                let c = if ended { 0 } else { *name.add(k) };
                if c == 0 {
                    ended = true;
                }
                (*pf).name[k] = c;
            }
            (*pf).flags = (where_ == 2) as i32;
            (*pf).unk24 = 0;
            (*pf).num_files = 0;
            (*pf).entries = null_mut();
            if where_ == 2 {
                packfile_log!(b"Adding CD PACKFILE : %s\n\0", name);
                return rs_files_packfile_load_cd(pf);
            }
            packfile_log!(b"Adding HARD DRIVE PACKFILE : %s\n\0", name);
            return rs_files_packfile_load_hdd(pf);
        }
        0
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_packfile_find_packfile(name: *const u8) -> *mut Packfile {
        count(C_PACKFILE_FIND_PACKFILE);
        let packs = addr_of_mut!(Packfiles) as *mut Packfile;
        let mut i = 0;
        while i < Num_packfiles {
            let pf = packs.offset(i as isize);
            if stricmp_eq(name, (*pf).name.as_ptr()) {
                return pf;
            }
            i += 1;
        }
        null_mut()
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_packfile_find(name: *const u8) -> *mut PackfileEntry {
        count(C_PACKFILE_FIND);
        let mut filename = [0u8; 256];
        files_cb_file_get_filename(filename.as_mut_ptr(), name);
        let hash = rs_files_packfile_hash(filename.as_ptr());
        let mut slot = hash % LOOKUP_SIZE;
        for _ in 0..LOOKUP_SIZE {
            let l = lookup(slot);
            if (*l).hash == -1 {
                return null_mut();
            }
            if (*l).hash == hash {
                if (*(*l).entry).name.is_null() {
                    return null_mut();
                }
                if stricmp_eq((*(*l).entry).name, filename.as_ptr()) {
                    return (*l).entry;
                }
            }
            slot += 1;
            if slot >= LOOKUP_SIZE {
                slot = 0;
            }
        }
        null_mut()
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_packfile_fopen(entry: *mut PackfileEntry) -> c_int {
        count(C_PACKFILE_FOPEN);
        let mut path = [0u8; 1024];
        if entry.is_null() || (*entry).packfile.is_null() || !(*entry).hdd_file.is_null() || !(*entry).cd_file.is_null() {
            return 0;
        }
        let pf = (*entry).packfile;
        if (*pf).flags & 1 != 0 {
            cat2(path.as_mut_ptr(), 128, files_cb_cd_root_path(), (*pf).name.as_ptr());
            (*entry).cd_file = files_w_fopen(path.as_ptr(), b"rb\0".as_ptr());
            if (*entry).cd_file.is_null() {
                return 0;
            }
            files_w_fseek((*entry).cd_file, (*entry).sector.wrapping_mul(SECTOR), 0);
        } else {
            cat2(path.as_mut_ptr(), 128, files_cb_install_path(), (*pf).name.as_ptr());
            (*entry).hdd_file = files_w_fopen(path.as_ptr(), b"rb\0".as_ptr());
            if (*entry).hdd_file.is_null() {
                return 0;
            }
            files_w_fseek((*entry).hdd_file, (*entry).sector.wrapping_mul(SECTOR), 0);
        }
        1
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_packfile_fclose(entry: *mut PackfileEntry) {
        count(C_PACKFILE_FCLOSE);
        if entry.is_null() || (*entry).packfile.is_null() {
            return;
        }
        if (*(*entry).packfile).flags & 1 != 0 {
            files_w_fclose((*entry).cd_file);
            (*entry).cd_file = null_mut();
        } else if !(*entry).hdd_file.is_null() {
            files_w_fclose((*entry).hdd_file);
            (*entry).hdd_file = null_mut();
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_packfile_fseek(entry: *mut PackfileEntry, offset: c_int, origin: c_int) -> c_int {
        count(C_PACKFILE_FSEEK);
        if entry.is_null() || (*entry).packfile.is_null() {
            return 0;
        }
        if (*(*entry).packfile).flags & 1 != 0 {
            let off = offset.wrapping_add((*entry).sector.wrapping_mul(SECTOR));
            return (files_w_fseek((*entry).cd_file, off, origin) == 0) as c_int;
        }
        if (*entry).hdd_file.is_null() {
            return 0;
        }
        let off = offset.wrapping_add((*entry).sector.wrapping_mul(SECTOR));
        (files_w_fseek((*entry).hdd_file, off, origin) == 0) as c_int
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_packfile_fread(buf: *mut c_void, size: c_int, cnt: c_int, entry: *mut PackfileEntry,
                                                     _unused: c_int) -> c_int {
        count(C_PACKFILE_FREAD);
        if entry.is_null() || (*entry).packfile.is_null() {
            packfile_log!(b"FREAD BAIL\n\0");
            return 0;
        }
        let fp = if (*(*entry).packfile).flags & 1 != 0 {
            (*entry).cd_file
        } else {
            if (*entry).hdd_file.is_null() {
                return 0;
            }
            (*entry).hdd_file
        };
        let r = files_w_fread(buf, size as isize as usize, cnt as isize as usize, fp);
        if rs_files_plant_fault != 0 && !(*entry).name.is_null() {
            plant_fault(buf as *mut u8, r.wrapping_mul(size as isize as usize), (*entry).name);
        }
        r as c_int
    }

    /// The planted fault: one byte of every read of a .tbl entry changed (byte 64, or the last byte of a shorter read).
    unsafe fn plant_fault(buf: *mut u8, n: usize, name: *const u8) {
        let len = strlen(name);
        if n == 0 || len < 4 || !stricmp_eq(name.add(len - 4), b".tbl\0".as_ptr()) {
            return;
        }
        let at = if n > 64 { 64 } else { n - 1 };
        *buf.add(at) ^= 0x01;
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_packfile_fstatus(_entry: *mut PackfileEntry) -> c_int {
        count(C_PACKFILE_FSTATUS);
        1
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_packfile_read_whole_file(buf: *mut u8, size: c_int, name: *const u8) -> c_int {
        count(C_PACKFILE_READ_WHOLE_FILE);
        let pf = rs_files_packfile_find_packfile(name);
        if pf.is_null() {
            packfile_log!(b"A\n\0");
            return 0;
        }
        if size < (*pf).file_size {
            packfile_log!(b"B : (%d %d)\n\0", size, (*pf).file_size);
            return 0;
        }
        if (*pf).flags & 1 == 0 {
            let fp = files_w_fopen((*pf).name.as_ptr(), b"rb\0".as_ptr());
            if fp.is_null() {
                packfile_log!(b"C\n\0");
                return 0;
            }
            files_w_fread(buf as *mut c_void, (*pf).file_size as isize as usize, 1, fp);
            files_w_fclose(fp);
        }
        1
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_packfile_find_in_packfile(vpp: *const u8, name: *const u8, size: *mut c_int,
                                                                offset: *mut c_int) -> c_int {
        count(C_PACKFILE_FIND_IN_PACKFILE);
        let pf = rs_files_packfile_find_packfile(vpp);
        if pf.is_null() {
            return 0;
        }
        let mut i = 0;
        while i < (*pf).num_files {
            let e = (*pf).entries.offset(i as isize);
            if stricmp_eq(name, (*e).name) {
                *size = (*e).size as c_int;
                *offset = (*e).sector.wrapping_mul(SECTOR);
                return 1;
            }
            i += 1;
        }
        0
    }

    // ---- Crc32 ------------------------------------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_crc_init_table(c: *mut Crc32) {
        count(C_CRC_INIT_TABLE);
        let t = addr_of_mut!(crc32_table) as *mut u32;
        for i in 0..256u32 {
            let v = crc_entry(i);
            (*c).value = v;
            *t.add(i as usize) = v;
        }
        crc32_table_inited = true;
        (*c).value = 0;
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_crc_init(c: *mut Crc32) {
        count(C_CRC_INIT);
        (*c).value = 0;
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_crc_update(c: *mut Crc32, buf: *const u8, len: c_int) -> u32 {
        count(C_CRC_UPDATE);
        if !crc32_table_inited {
            rs_files_crc_init_table(c);
        }
        let t = addr_of_mut!(crc32_table) as *const u32;
        let mut n = len;
        let mut i: usize = 0;
        let mut v = (*c).value;
        while n != 0 {
            n = n.wrapping_sub(1);
            v = *t.add(((v & 0xff) ^ *buf.add(i) as u32) as usize) ^ (v >> 8);
            i = i.wrapping_add(1);
        }
        (*c).value = v;
        v
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_crc_get(c: *mut Crc32) -> u32 {
        count(C_CRC_GET);
        (*c).value
    }

    // ---- StringPool ---------------------------------------------------------------------------------------------------------

    const STRINGPOOL_CPP: &[u8] = b"D:\\projects\\Summoner\\pccode\\vsdk\\os\\stringpool.cpp\0";

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_sp_init(sp: *mut StringPool, p: *mut u8, max_length: c_int, allocated: bool) {
        count(C_SP_INIT);
        (*sp).allocated = allocated;
        (*sp).max_length = max_length;
        (*sp).length = 0;
        (*sp).pool = p;
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_sp_allocate(sp: *mut StringPool, max_length: c_int) {
        count(C_SP_ALLOCATE);
        (*sp).allocated = true;
        (*sp).max_length = max_length;
        (*sp).length = 0;
        (*sp).count = 0;
        (*sp).pool = files_w_new_chars(max_length as isize as usize);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_sp_reset(sp: *mut StringPool) {
        count(C_SP_RESET);
        (*sp).length = 0;
        (*sp).count = 0;
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_sp_release(sp: *mut StringPool) {
        count(C_SP_RELEASE);
        if !(*sp).pool.is_null() {
            if (*sp).allocated {
                files_w_delete_chars((*sp).pool, 1);
            }
            (*sp).pool = null_mut();
            (*sp).allocated = false;
            (*sp).length = 0;
            (*sp).max_length = 0;
            (*sp).count = 0;
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_sp_get_length(sp: *mut StringPool) -> c_int {
        count(C_SP_GETLENGTH);
        (*sp).length
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_sp_add(sp: *mut StringPool, s: *const u8) -> *mut u8 {
        count(C_SP_ADD);
        if s.is_null() {
            return null_mut();
        }
        let len = strlen(s) as i32;
        let new_length = (*sp).length.wrapping_add(len).wrapping_add(1);
        let dest = (*sp).pool.offset((*sp).length as isize);
        if new_length > (*sp).max_length {
            error(STRINGPOOL_CPP, 233, b"Length of string pool exceeded.\0".as_ptr());
        }
        (*sp).length = new_length;
        strcpy(dest, s);
        (*sp).count += 1;
        dest
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_sp_add_unique(sp: *mut StringPool, s: *const u8) -> *const u8 {
        count(C_SP_ADDUNIQUE);
        if s.is_null() {
            return null();
        }
        let mut p = (*sp).pool;
        let mut i = 0;
        while i < (*sp).count {
            if stricmp_eq(p, s) {
                break;
            }
            p = p.add(strlen(p) + 1);
            i += 1;
        }
        if i != (*sp).count {
            return p;
        }
        rs_files_sp_add(sp, s)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_sp_add_quoted(sp: *mut StringPool, tf: *mut c_void) -> *mut u8 {
        count(C_SP_ADDQUOTED);
        let mut buf = [0u8; 256];
        files_cb_parse_string(tf, buf.as_mut_ptr(), 256, b'"' as c_char, b'"' as c_char);
        rs_files_sp_add(sp, buf.as_ptr())
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_sp_add_unique_quoted(sp: *mut StringPool, tf: *mut c_void) -> *const u8 {
        count(C_SP_ADDUNIQUEQUOTED);
        let mut buf = [0u8; 256];
        files_cb_parse_string(tf, buf.as_mut_ptr(), 256, b'"' as c_char, b'"' as c_char);
        rs_files_sp_add_unique(sp, buf.as_ptr())
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_sp_set_length(sp: *mut StringPool, length: u32) {
        count(C_SP_SETLENGTH);
        if length <= (*sp).max_length as u32 {
            (*sp).length = length as i32;
        }
    }

    // ---- cmdline.cpp --------------------------------------------------------------------------------------------------------

    const CMDLINE_CPP: &[u8] = b"D:\\projects\\Summoner\\pccode\\vsdk\\os\\cmdline.cpp\0";
    /// The original's command-line buffers are 1 KB (cmd_line, options) and 512 bytes (the joined argument); the
    /// Windows command line can reach 32,767 characters, so the Rust's are large enough for any, and an overflow of
    /// the original's is counted.
    const BIG: usize = 36 * 1024;

    #[inline]
    unsafe fn args() -> *mut CmdArg {
        addr_of_mut!(cmdline_args) as *mut CmdArg
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_cmdline_init(check_unknown: bool, _unused: c_int) {
        count(C_CMDLINE_INIT);
        let mut cmd_line = [0u8; BIG];
        let mut options = [0u8; BIG];
        let no_options = [0u8; 4];
        strcpy(cmd_line.as_mut_ptr(), files_w_GetCommandLineA());
        strcat(cmd_line.as_mut_ptr(), b" \0".as_ptr());
        rs_files_reg_read_string(null(), b"CmdLineOptions\0".as_ptr(), options.as_mut_ptr(), no_options.as_ptr());
        if strlen(options.as_ptr()) >= 1024 {
            count(E_OVERFLOW);
        }
        strcat(cmd_line.as_mut_ptr(), options.as_ptr());
        if strlen(cmd_line.as_ptr()) >= 1024 {
            count(E_OVERFLOW);
        }
        rs_files_cmdline_parse(cmd_line.as_mut_ptr(), check_unknown, true);
        files_w_atexit(files_cb_cmdline_free_public);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_cmdline_free() {
        count(C_CMDLINE_FREE);
        let head = files_cmdline_head;
        let mut p = (*head).next;
        while p != head {
            rs_files_clp_free_arg(p);
            (*p).name_found = false;
            p = (*p).next;
        }
        let mut i = 0;
        while i < cmdline_num_args {
            let a = args().offset(i as isize);
            if !(*a).arg.is_null() {
                files_w_delete_chars((*a).arg, 0);
                (*a).arg = null_mut();
            }
            i += 1;
        }
        cmdline_num_args = 0;
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_cmdline_parse(cmd_line: *mut u8, check_unknown: bool, skip_first: bool) {
        count(C_CMDLINE_PARSE);
        rs_files_cmdline_split(cmd_line, skip_first);
        rs_files_cmdline_match_params();
        if check_unknown {
            rs_files_cmdline_check_unknown(cmd_line);
        }
    }

    /// The CRT's strtok on " \t", its saved position in `state` (the CRT's own state is not touched: every other
    /// strtok caller in the game starts with a new string, so nothing reads it after; notes).
    unsafe fn strtok(s: *mut u8, state: &mut *mut u8) -> *mut u8 {
        let mut p = if s.is_null() { *state } else { s };
        if p.is_null() {
            return null_mut();
        }
        while *p == b' ' || *p == b'\t' {
            p = p.add(1);
        }
        if *p == 0 {
            *state = p;
            return null_mut();
        }
        let tok = p;
        while *p != 0 && *p != b' ' && *p != b'\t' {
            p = p.add(1);
        }
        if *p != 0 {
            *p = 0;
            *state = p.add(1);
        } else {
            *state = p;
        }
        tok
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_cmdline_split(cmd_line: *mut u8, skip_first: bool) {
        count(C_CMDLINE_SPLIT);
        let mut in_quotes = false;
        let mut buf = [0u8; BIG];
        for i in 0..MAX_CMDLINE_ARGS {
            (*args().add(i)).arg = null_mut();
            (*args().add(i)).is_done = false;
        }
        let mut state: *mut u8 = null_mut();
        let mut tok = strtok(cmd_line, &mut state);
        if skip_first {
            tok = strtok(null_mut(), &mut state);
        }
        while !tok.is_null() {
            if !in_quotes {
                strcpy(buf.as_mut_ptr(), tok);
            } else {
                strcat(buf.as_mut_ptr(), b" \0".as_ptr());
                strcat(buf.as_mut_ptr(), tok);
            }
            if strlen(buf.as_ptr()) >= 512 {
                count(E_OVERFLOW);
            }
            let quote = strchr(tok, b'"');
            if !quote.is_null() && quote == strrchr(tok, b'"') {
                in_quotes = !in_quotes;
            }
            if !in_quotes {
                // no bound against MAX_CMDLINE_ARGS, as in the original
                let a = args().offset(cmdline_num_args as isize);
                (*a).arg = files_w_new_chars(strlen(buf.as_ptr()) + 1);
                (*a).is_done = false;
                strcpy((*a).arg, buf.as_ptr());
                cmdline_num_args += 1;
                buf[0] = 0;
            }
            tok = strtok(null_mut(), &mut state);
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_cmdline_match_params() {
        count(C_CMDLINE_MATCH_PARAMS);
        let head = files_cmdline_head;
        let mut p = (*head).next;
        while p != head {
            let mut i = 0;
            while i < cmdline_num_args {
                if stricmp_eq((*p).name, (*args().offset(i as isize)).arg) {
                    (*p).name_found = true;
                    rs_files_cmdline_take_argument(p, i);
                }
                i += 1;
            }
            p = (*p).next;
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_cmdline_take_argument(param: *mut CmdLineParam, index: c_int) {
        count(C_CMDLINE_TAKE_ARGUMENT);
        (*args().offset(index as isize)).is_done = true;
        if (*param).has_argument {
            let next = index + 1;
            if next < cmdline_num_args {
                let a = (*args().offset(next as isize)).arg;
                if *a == b'-' {
                    // the original formats a message into a 256-byte local and drops it
                    const FIXED: usize = 85; // the format's length without its two %s
                    if FIXED + strlen((*args().offset(index as isize)).arg) + strlen(a) > 255 {
                        count(E_MSG_OVERFLOW);
                    }
                    return;
                }
                let len = strlen(a) as i32;
                if len > 0 {
                    (*param).arg = files_w_new_chars((len + 1) as usize);
                    strcpy((*param).arg, (*args().offset(next as isize)).arg);
                    (*args().offset(next as isize)).is_done = true;
                }
            }
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_cmdline_check_unknown(_cmd_line: *mut u8) {
        count(C_CMDLINE_CHECK_UNKNOWN);
        let head = files_cmdline_head;
        let mut i = 0;
        while i < cmdline_num_args {
            let mut p = (*head).next;
            while p != head {
                if stricmp_eq((*p).name, (*args().offset(i as isize)).arg) {
                    if (*p).has_argument {
                        i += 1;
                    }
                    break;
                }
                p = (*p).next;
            }
            let a = (*args().offset(i as isize)).arg;
            if p == head && *a == b'-' {
                let mut msg = [0u8; BIG];
                put(msg.as_mut_ptr(), b"Unrecognized command line parameter \0");
                strcat(msg.as_mut_ptr(), a);
                if strlen(msg.as_ptr()) > 255 {
                    count(E_MSG_OVERFLOW);
                }
                error(CMDLINE_CPP, 260, msg.as_ptr());
            }
            i += 1;
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_clp_free_arg(p: *mut CmdLineParam) {
        count(C_CLP_FREE_ARG);
        if !(*p).arg.is_null() {
            files_w_delete_chars((*p).arg, 0);
            (*p).arg = null_mut();
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_clp_found(p: *mut CmdLineParam) -> bool {
        count(C_CLP_FOUND);
        (*p).name_found
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_clp_get_arg_int(p: *mut CmdLineParam) -> c_int {
        count(C_CLP_GET_ARG_INT);
        let a = (*p).arg;
        atoi_bytes(core::slice::from_raw_parts(a, strlen(a)))
    }

    // ---- registry.cpp -------------------------------------------------------------------------------------------------------

    const REGISTRY_CPP: &[u8] = b"D:\\projects\\Summoner\\pccode\\vsdk\\os\\registry.cpp\0";
    const KEY_ALL_ACCESS: u32 = 0xf003f;
    const KEY_QUERY_VALUE: u32 = 1;
    #[inline]
    fn hkey(v: u32) -> HKEY {
        v as i32 as isize as HKEY
    }
    /// The original's path buffers are 1 KB; the Rust's are larger and an overflow is counted.
    const PATH: usize = 8192;

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_reg_write(subkey: *const u8, name: *const u8, ty: u32, data: *const u8, size: u32) -> c_int {
        count(C_REG_WRITE);
        let mut h: HKEY = null_mut();
        let mut disposition: u32 = 0;
        let mut path = [0u8; PATH];
        let mut class = [0u8; 4];
        let mut rval = 0;
        let root = rs_files_reg_resolve_key(path.as_mut_ptr(), subkey);
        if files_w_RegCreateKeyExA(root, path.as_ptr(), 0, class.as_mut_ptr(), 0, KEY_ALL_ACCESS, null_mut(), &mut h,
                                   &mut disposition) != 0 {
            msg_check(28, path.as_ptr());
            rval = -1;
        } else if files_w_RegSetValueExA(h, name, 0, ty, data, size) != 0 {
            msg_check(28, name);
            rval = -1;
        }
        if !h.is_null() {
            files_w_RegCloseKey(h);
        }
        rval
    }

    /// A dropped error message into a 256-byte local: `fixed` bytes of format around one %s.
    unsafe fn msg_check(fixed: usize, s: *const u8) {
        if !s.is_null() && fixed + strlen(s) > 255 {
            count(E_MSG_OVERFLOW);
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_reg_resolve_key(out_path: *mut u8, subkey: *const u8) -> HKEY {
        count(C_REG_RESOLVE_KEY);
        let mut root = hkey(0x8000_0001);
        let app = addr_of_mut!(os_registry_app_key) as *mut u8;
        if !subkey.is_null() {
            let mut prefix = true;
            for (k, &c) in b"hkey".iter().enumerate() {
                if tolower_c(*subkey.add(k) as i32) != c as i32 {
                    prefix = false;
                    break;
                }
            }
            if prefix {
                let mut name = [0u8; PATH];
                let mut p = subkey;
                let mut d = 0usize;
                while *p != 0 && *p != b'\\' {
                    name[d] = *p;
                    p = p.add(1);
                    d += 1;
                }
                if d >= 256 {
                    count(E_OVERFLOW);
                }
                root = rs_files_reg_hkey_from_string(name.as_ptr());
                // past the backslash, or past the terminator when there is none (the original's defect, kept)
                p = p.add(1);
                let mut o = out_path;
                while *p != 0 {
                    *o = *p;
                    o = o.add(1);
                    p = p.add(1);
                }
                *o = 0;
            } else {
                strcpy(out_path, app);
                strcat(out_path, b"\\\0".as_ptr());
                strcat(out_path, subkey);
            }
        } else {
            strcpy(out_path, app);
        }
        if strlen(out_path) >= 1024 {
            count(E_OVERFLOW);
        }
        root
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_reg_hkey_from_string(s: *const u8) -> HKEY {
        count(C_REG_HKEY_FROM_STRING);
        if stricmp_eq(s, b"HKEY_CLASSES_ROOT\0".as_ptr()) {
            return hkey(0x8000_0000);
        }
        if stricmp_eq(s, b"HKEY_CURRENT_USER\0".as_ptr()) {
            return hkey(0x8000_0001);
        }
        if stricmp_eq(s, b"HKEY_LOCAL_MACHINE\0".as_ptr()) {
            return hkey(0x8000_0002);
        }
        if stricmp_eq(s, b"HKEY_USERS\0".as_ptr()) {
            return hkey(0x8000_0003);
        }
        let mut msg = [0u8; PATH + 64];
        put(msg.as_mut_ptr(), b"Bogus HKEY_ string: \0");
        strcat(msg.as_mut_ptr(), s);
        if strlen(msg.as_ptr()) > 255 {
            count(E_MSG_OVERFLOW);
        }
        error(REGISTRY_CPP, 185, msg.as_ptr());
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_reg_read(subkey: *const u8, name: *const u8, data: *mut u8, size: u32) -> c_int {
        count(C_REG_READ);
        let mut h: HKEY = null_mut();
        let mut path = [0u8; PATH];
        let mut size = size;
        let mut rval = -1;
        let root = rs_files_reg_resolve_key(path.as_mut_ptr(), subkey);
        if files_w_RegOpenKeyExA(root, path.as_ptr(), 0, KEY_QUERY_VALUE, &mut h) != 0 {
            msg_check(28, path.as_ptr());
        } else if files_w_RegQueryValueExA(h, name, null_mut(), null_mut(), data, &mut size) != 0 {
            msg_check(52, name);
        } else {
            rval = 0;
        }
        if !h.is_null() {
            files_w_RegCloseKey(h);
        }
        rval
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_reg_set_app_key(company: *const u8, app: *const u8) -> c_int {
        count(C_REG_SET_APP_KEY);
        let key = addr_of_mut!(os_registry_app_key) as *mut u8;
        put(key, b"Software\\\0");
        if !company.is_null() {
            strcat(key, company);
        }
        if !app.is_null() {
            strcat(key, b"\\\0".as_ptr());
            strcat(key, app);
        }
        os_registry_app_key_set = true;
        0
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_reg_read_string_nodefault(subkey: *const u8, name: *const u8, out: *mut u8) -> c_int {
        count(C_REG_READ_STRING_NODEFAULT);
        // Settled (files.md): zeros, as the C++ under RUST_FILES / SETTLE_UNINIT (an unterminated value read past it)
        let mut buf = [0u8; 1024 + 1];
        if rs_files_reg_read(subkey, name, buf.as_mut_ptr(), 1024) == 0 {
            strcpy(out, buf.as_ptr());
            return 0;
        }
        -1
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_reg_read_string(subkey: *const u8, name: *const u8, out: *mut u8, default: *const u8) {
        count(C_REG_READ_STRING);
        let mut buf = [0u8; 1024 + 1];
        if rs_files_reg_read(subkey, name, buf.as_mut_ptr(), 1024) == 0 {
            strcpy(out, buf.as_ptr());
        } else {
            strcpy(out, default);
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_reg_write_string(subkey: *const u8, name: *const u8, s: *const u8) -> c_int {
        count(C_REG_WRITE_STRING);
        rs_files_reg_write(subkey, name, 1, s, strlen(s) as u32)
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_reg_read_dword(subkey: *const u8, name: *const u8, out: *mut u32, default: u32) -> c_int {
        count(C_REG_READ_DWORD);
        if rs_files_reg_read(subkey, name, out as *mut u8, 4) == 0 {
            return 0;
        }
        *out = default;
        -1
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_reg_write_dword(subkey: *const u8, name: *const u8, value: u32) -> c_int {
        count(C_REG_WRITE_DWORD);
        let v = value;
        rs_files_reg_write(subkey, name, 4, &v as *const u32 as *const u8, 4)
    }

    // ---- summoner_cd.cpp (the 64-bit build: SHIPPED_NOCD and MODERN_BUILD) -------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_cd_find_drive(volume: *const u8) -> c_int {
        count(C_CD_FIND_DRIVE);
        // Settled (files.md): the original leaves cwd unwritten when the current directory does not fit.
        let mut cwd = [0u8; 260];
        let mut fd = [0u8; 600];
        let mut label = [0u8; 256];
        let mut result = -1;
        let mut found = 0;
        files_w_GetCurrentDirectoryA(260, cwd.as_mut_ptr());
        for i in 0..26 {
            let mut root = *b".\\\\\0";
            root[0] = b'.';
            files_w_GetDriveTypeA(root.as_ptr());
            result = -3;
            files_w_GetVolumeInformationA(root.as_ptr(), label.as_mut_ptr(), 256, null_mut(), null_mut(), null_mut(), null_mut(), 0);
            let mut path = [0u8; 512];
            let mut has_setup = 0;
            let mut has_levelm = 0;
            strcpy(path.as_mut_ptr(), root.as_ptr());
            strcat(path.as_mut_ptr(), b"setup.exe\0".as_ptr());
            let h = files_w_findfirst(path.as_ptr(), fd.as_mut_ptr() as *mut c_void);
            if h != -1 {
                has_setup = 1;
                files_w_findclose(h);
            }
            strcpy(path.as_mut_ptr(), root.as_ptr());
            strcat(path.as_mut_ptr(), b"levelm.vpp\0".as_ptr());
            let h = files_w_findfirst(path.as_ptr(), fd.as_mut_ptr() as *mut c_void);
            if h != -1 {
                has_levelm = 1;
                files_w_findclose(h);
            }
            if !volume.is_null() {
                if stricmp_eq(volume, b"SUMMONER_1\0".as_ptr()) && has_setup != 0 {
                    found = 1;
                }
                if stricmp_eq(volume, b"SUMMONER_2\0".as_ptr()) && has_levelm != 0 {
                    found = 1;
                }
            } else if has_setup != 0 || has_levelm != 0 {
                found = 1;
            }
            if found != 0 {
                files_w_GetDriveTypeA(root.as_ptr());
                result = i;
                break;
            }
        }
        files_w_SetCurrentDirectoryA(cwd.as_ptr());
        result
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_cd_select_drive() -> c_int {
        count(C_CD_SELECT_DRIVE);
        // the "Using %s for Summoner CD" message goes to a dropped local (cd_root holds at most ".\")
        rs_files_cd_set_root(rs_files_cd_find_drive(null()))
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_cd_set_root(drive: c_int) -> c_int {
        count(C_CD_SET_ROOT);
        let r = addr_of_mut!(cd_root) as *mut u8;
        if drive < 0 {
            *r = 0;
            return 0;
        }
        put(r, b".\\\0");
        files_cb_file_set_cd_root(r);
        1
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_cd_has_level_data() -> c_int {
        count(C_CD_HAS_LEVEL_DATA);
        let mut path = [0u8; PATH];
        files_cb_file_get_full_dir(files_cb_path_models_levels_copy(), path.as_mut_ptr());
        // sprintf(path, "%s\\eleh.s3d", path): its own source; UCRT appends (the difftest compares it)
        strcat(path.as_mut_ptr(), b"\\eleh.s3d\0".as_ptr());
        if strlen(path.as_ptr()) >= 256 {
            count(E_OVERFLOW);
        }
        let fp = files_w_fopen(path.as_ptr(), b"rb\0".as_ptr());
        if !fp.is_null() {
            files_w_fclose(fp);
            return 1;
        }
        0
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_cd_check() {
        count(C_CDCHECK);
        if rs_files_cd_has_level_data() != 0 {
            return;
        }
        files_w_os_poll();
        let mut drive = rs_files_cd_find_drive(null());
        while drive < 0 {
            if files_w_MessageBoxA(null_mut(), files_cb_xstr(935), files_cb_xstr(936), 0x50001) == 2 {
                files_w_exit(1);
            }
            files_w_os_poll();
            drive = rs_files_cd_find_drive(null());
        }
        rs_files_cd_set_root(drive);
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_cd_prompt_disc2() {
        count(C_CD_PROMPT_DISC2);
        let mut drive;
        loop {
            let text = files_cb_xstr(937);
            drive = rs_files_cd_find_drive(b"SUMMONER_2\0".as_ptr());
            if drive < 0 {
                let mut w: c_int = 0;
                let mut h: c_int = 0;
                files_w_gr_get_string_size(&mut w, &mut h, text, -1, -1);
                w += 6;
                h += 6;
                let x = (files_w_gr_screen_width() - w) / 2;
                let y = files_w_gr_screen_height() / 2;
                files_w_gr_clear();
                files_w_ui_draw_text_box(x, y, w, h);
                files_w_gr_string(x + 3, y + 2, text, -1);
                if files_w_key_inkey() == 1 {
                    files_w_exit(1);
                }
                files_w_gr_flip();
                files_w_os_poll();
                files_w_timer_wait(300);
            }
            if drive >= 0 {
                break;
            }
        }
        rs_files_cd_set_root(drive);
    }

    // ---- the build stamp -----------------------------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_build_stamp_check() -> c_int {
        count(C_BUILD_STAMP_CHECK);
        let mut result = 3;
        if build_stamp_checksum != 0x0101_0101 {
            let name = addr_of_mut!(build_stamp_name) as *const u8;
            let sum = stamp_sum(core::slice::from_raw_parts(name, strlen(name)));
            result = 0;
            if sum != build_stamp_checksum {
                result = 1;
            }
            if build_stamp_expiry != 0x0202_0202 {
                let expiry = build_stamp_expiry;
                if files_w_time(null_mut()) > expiry as i64 {
                    result = 2;
                }
            }
        }
        result
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_build_stamp_get_name(out: *mut u8, _size: c_int) {
        count(C_BUILD_STAMP_GET_NAME);
        strcpy(out, addr_of_mut!(build_stamp_name) as *const u8);
    }

    // ---- LineFile -------------------------------------------------------------------------------------------------------------

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_lf_open_read(f: *mut LineFile, name: *const u8, size: c_int) -> c_int {
        count(C_LF_OPEN_READ);
        if !(*f).fp.is_null() {
            rs_files_lf_close(f);
        }
        (*f).flags &= !LINEFILE_EOF;
        (*f).fp = files_w_fopen(name, b"rb\0".as_ptr());
        if (*f).fp.is_null() {
            return 1;
        }
        files_w_setvbuf((*f).fp, null_mut(), 4, 0);
        (*f).buffer_size = size;
        (*f).buffer = files_w_allocate_in_commonblock(size);
        (*f).count = 0;
        let err = rs_files_lf_detect_eol(f);
        if err != 0 {
            rs_files_lf_close(f);
        }
        (*f).flags |= LINEFILE_READ;
        err
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_lf_open_write(f: *mut LineFile, name: *const u8, append: bool, size: c_int) -> c_int {
        count(C_LF_OPEN_WRITE);
        if !(*f).fp.is_null() {
            rs_files_lf_close(f);
        }
        (*f).fp = files_w_fopen(name, if append { b"ab\0".as_ptr() } else { b"wb\0".as_ptr() });
        if (*f).fp.is_null() {
            return 1;
        }
        files_w_setvbuf((*f).fp, null_mut(), 0, size as isize as usize);
        (*f).flags &= !LINEFILE_READ;
        0
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_lf_detect_eol(f: *mut LineFile) -> c_int {
        count(C_LF_DETECT_EOL);
        let err = rs_files_lf_fill_buffer(f);
        if err != 0 {
            return err;
        }
        let n = (*f).count as isize as usize;
        let lf = memchr((*f).buffer, b'\n', n);
        let cr = memchr((*f).buffer, b'\r', n);
        let crlf = !cr.is_null() && (cr.offset_from((*f).buffer) as i64) < ((*f).count as i64 - 1) && *cr.add(1) == b'\n';
        if !crlf {
            if !lf.is_null() {
                if !cr.is_null() {
                    (*f).flags |= LINEFILE_EOL_ANY;
                } else {
                    (*f).flags = ((*f).flags & !LINEFILE_EOL_CR) | LINEFILE_EOL_LF;
                }
            } else if !cr.is_null() {
                (*f).flags = ((*f).flags & !LINEFILE_EOL_LF) | LINEFILE_EOL_CR;
            } else {
                (*f).flags |= LINEFILE_EOL_ANY;
            }
        } else {
            let next = cr.add(1);
            if cr > next || (!lf.is_null() && (lf > next || lf < cr)) {
                (*f).flags |= LINEFILE_EOL_ANY;
            } else {
                (*f).flags &= !LINEFILE_EOL_MASK;
            }
        }
        0
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_lf_fill_buffer(f: *mut LineFile) -> c_int {
        count(C_LF_FILL_BUFFER);
        if (*f).count != 0 && (*f).cur > (*f).buffer {
            core::ptr::copy((*f).cur, (*f).buffer, (*f).count as isize as usize);
            (*f).end = (*f).end.offset((*f).buffer.offset_from((*f).cur));
            (*f).cur = (*f).buffer;
        } else if (*f).count == 0 {
            (*f).cur = (*f).buffer;
            (*f).end = (*f).buffer;
        }
        if (*f).flags & LINEFILE_EOF == 0 {
            let want = ((*f).buffer.offset((*f).buffer_size as isize)).offset_from((*f).end) as i32;
            let got = files_w_fread((*f).end as *mut c_void, 1, want as isize as usize, (*f).fp) as i32;
            (*f).end = (*f).end.offset(got as isize);
            (*f).count = (*f).count.wrapping_add(got);
            if (got as u32) < (want as u32) {
                (*f).flags |= LINEFILE_EOF;
            }
        }
        0
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_lf_close(f: *mut LineFile) {
        count(C_LF_CLOSE);
        if !(*f).fp.is_null() {
            files_w_fclose((*f).fp);
            (*f).fp = null_mut();
        }
        if !(*f).buffer.is_null() {
            files_w_deallocate_from_commonblock((*f).buffer);
            (*f).buffer = null_mut();
        }
    }

    #[no_mangle]
    #[allow(unused_assignments)]
    pub unsafe extern "C" fn rs_files_lf_read_line(f: *mut LineFile, buf: *mut u8, size: c_int) -> *mut u8 {
        count(C_LF_READ_LINE);
        let start = buf;
        let mut buf = buf;
        if (*f).fp.is_null() || buf.is_null() {
            return null_mut();
        }
        if (*f).count == 0 && (*f).flags & LINEFILE_EOF != 0 {
            return null_mut();
        }
        let mut eol: *mut u8 = null_mut();
        let mut left: i32 = size.wrapping_sub(1);
        while left != 0 {
            let mut n = (*f).count;
            if n == 0 && (*f).flags & LINEFILE_EOF != 0 {
                break;
            }
            if (left as u32) <= (n as u32) {
                n = left;
            }
            let cur = (*f).cur;
            match ((*f).flags >> 2) & 3 {
                0 => {
                    eol = cur;
                    while !eol.is_null() {
                        let k = (n as i64 - eol.offset_from(cur) as i64) as i32;
                        eol = memchr(eol, b'\r', k as isize as usize);
                        if eol.is_null() {
                            break;
                        }
                        // reads one byte past the chunk when a '\r' ends it, as the original
                        if *eol.add(1) == b'\n' {
                            break;
                        }
                        eol = eol.add(1);
                    }
                }
                1 => eol = memchr(cur, b'\n', n as isize as usize),
                2 => eol = memchr(cur, b'\r', n as isize as usize),
                _ => {
                    let lf = memchr(cur, b'\n', n as isize as usize);
                    let cr = memchr(cur, b'\r', n as isize as usize);
                    eol = if lf.is_null() {
                        cr
                    } else if cr.is_null() {
                        lf
                    } else if lf < cr {
                        lf
                    } else {
                        cr
                    };
                }
            }
            if !eol.is_null() {
                n = eol.offset_from(cur) as i32;
            }
            core::ptr::copy(cur, buf, n as isize as usize);
            buf = buf.offset(n as isize);
            left = left.wrapping_sub(n);
            if !eol.is_null() {
                n += if (*f).flags & LINEFILE_EOL_MASK != 0 { 1 } else { 2 };
            }
            (*f).cur = (*f).cur.offset(n as isize);
            (*f).count = (*f).count.wrapping_sub(n);
            if (*f).count == 0 {
                rs_files_lf_fill_buffer(f);
            }
            if !eol.is_null() {
                break;
            }
        }
        *buf = 0;
        start
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_lf_write(f: *mut LineFile, s: *const u8) -> c_int {
        count(C_LF_WRITE);
        let mut s = s;
        let eol_s = LineFile_eol;
        while *s != 0 {
            let cr = strchr(s, b'\r');
            let lf = strchr(s, b'\n');
            if cr.is_null() && lf.is_null() {
                return (files_w_fwrite(s as *const c_void, strlen(s), 1, (*f).fp) != 1) as c_int;
            }
            let mut crlf = false;
            let eol;
            if !cr.is_null() {
                if !lf.is_null() {
                    if lf == cr.add(1) {
                        crlf = true;
                        eol = lf;
                    } else if cr >= lf {
                        eol = lf;
                    } else {
                        eol = cr;
                    }
                } else {
                    eol = cr;
                }
            } else {
                eol = lf;
            }
            if eol != s {
                if crlf {
                    if cr != s
                        && files_w_fwrite(s as *const c_void, (eol.offset_from(s) - 1) as usize, 1, (*f).fp) != 1
                    {
                        return 1;
                    }
                } else if files_w_fwrite(s as *const c_void, eol.offset_from(s) as usize, 1, (*f).fp) != 1 {
                    return 1;
                }
            }
            if files_w_fwrite(eol_s as *const c_void, strlen(eol_s), 1, (*f).fp) != 1 {
                return 1;
            }
            s = eol.add(1);
        }
        0
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_lf_flush(f: *mut LineFile) {
        count(C_LF_FLUSH);
        if !(*f).fp.is_null() && (*f).flags & LINEFILE_READ == 0 {
            files_w_fflush((*f).fp);
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn rs_files_linefile_open(name: *const u8, size: c_int) -> *mut LineFile {
        count(C_LINEFILE_OPEN);
        let f = files_w_linefile_new();
        if f.is_null() {
            return null_mut();
        }
        if rs_files_lf_open_read(f, name, size) != 0 {
            files_w_linefile_delete(f);
            return null_mut();
        }
        f
    }
}
