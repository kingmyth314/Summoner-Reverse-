//! Round 7 of the parallel Rust port (2026-12-16): the virtual files, vsdk/unnamed_vfile_0x5128b0.cpp (the search
//! paths, the four open-file slots, File's find / open / close / seek, FileReader), vsdk/unnamed_vfile_rw_0x525720.cpp
//! (File's typed readers, writers and sync calls, the buffered read) and vsdk/unnamed_vfile_array_0x544e50.cpp (the
//! array helpers). Notes: src/rust/notes/vfile.md. Glue: src/decomp/modern/rust_vfile.cpp; header
//! src/decomp/include/engine/rust/vfile_rust.h.
//!
//! The data stays C++'s (file_path_table, file_slots, install_path, ...): `#[repr(C)]` mirrors of the 64-bit layouts,
//! asserted on both sides. Every call that touches the world goes through the glue's `vfile_w_*` shims (in a check-mode
//! comparison the C++ side records them and this side replays them); the other calls out of the units go through
//! `vfile_*` shims. Indexing is raw pointer arithmetic, as the C++'s (`file_slots[-1]` is a read before the array, not a
//! panic). Calls between the ported functions stay Rust.
//!
//! The 64-bit experimental build is the reference: the FIXED_BUILD short-path block of file_init (C310) and the
//! MODERN_BUILD stores of read_matrix43 are ported as that build compiles them, and File::find reads its unwritten
//! `ext` as "" (the settle site, also in the C++ under RUST_VFILE / SETTLE_UNINIT).
#![cfg(not(test))]
#![allow(non_upper_case_globals, non_snake_case, clippy::missing_safety_doc, static_mut_refs)]

use core::ffi::c_void;
use core::ptr::{addr_of, addr_of_mut, null, null_mut};

// ---- Counters: one per ported function (the glue's fn_names order), then events --------------------------------------

macro_rules! fns {
    ($($name:ident),* $(,)?) => {
        #[allow(dead_code, non_camel_case_types)]
        #[repr(usize)]
        enum Fi { $($name,)* Count }
        $(#[allow(dead_code)] pub const $name: usize = Fi::$name as usize;)*
        pub const F_COUNT: usize = Fi::Count as usize;
    };
}
fns!(
    F_FILE_GET_FULL_DIR, F_FILE_MAKE_PATH, F_FILE_MAKE_CD_PATH, F_FILE_PATH_ID_VALID, F_FILE_SHUTDOWN, F_FILE_INIT,
    F_FILE_ADD_PATH, F_FILE_REMOVE_PATH, F_FILE_CHANGE_EXT, F_FILE_STRIP_EXT, F_FILE_GET_FILENAME, F_FILE_GET_EXT,
    F_FILE_MAKE_PATH_DIRS, F_FILE_MAKE_DIRS, F_VFILE_RAISE, F_VFILE_LOWER, F_FILE_FIND_FILES, F_FILE_EXISTS_ON_DISK,
    F_FILE_DELETE, F_FILE_CHDRIVE, F_FILE_CHDIR, F_FILE_SET_CD_ROOT,
    F_FR_ATTACH_MEMORY, F_FR_ATTACH_FILE, F_FR_TELL, F_FR_SEEK, F_FR_EOF, F_FR_ERROR, F_FR_READ, F_FR_READ_INT,
    F_FR_READ_FLOAT, F_FR_READ_INT16, F_FR_READ_UINT16, F_FR_READ_INT8, F_FR_READ_UINT8, F_FR_READ_VECTOR,
    F_FR_READ_QUATERNION, F_FR_READ_STRING,
    F_FIND_AT, F_FIND_IN_PATH, F_IS_ABSOLUTE_PATH, F_GET_PACKFILE_PATH, F_FIND_FREE_SLOT, F_CHECK_FLAGS,
    F_CHECK_VERSION, F_GET_VERSION, F_SET_VERSION, F_GET_FULL_PATH, F_FIND, F_OPEN_FOUND, F_OPEN, F_CLOSE,
    F_GET_ASYNC_STATUS, F_SIZE, F_SEEK, F_TELL, F_EOF, F_ERROR, F_IS_OPEN, F_DELETE, F_MAKE_BACKUP,
    F_READ_STRING_RAW, F_READ_BOOL, F_READ_INT8, F_READ_UINT8, F_READ_INT16, F_READ_UINT16, F_READ_INT, F_READ_UINT,
    F_READ_FLOAT, F_READ_VECTOR, F_READ_QUATERNION, F_READ_MATRIX, F_READ_MATRIX43, F_READ_STRING_OBJ,
    F_READ_STRING_BUF, F_READ_STRING, F_READ_LINE, F_READ,
    F_WRITE_BOOL, F_WRITE_INT8, F_WRITE_UINT8, F_WRITE_INT16, F_WRITE_UINT16, F_WRITE_INT, F_WRITE_UINT,
    F_WRITE_FLOAT, F_WRITE_VECTOR, F_WRITE_QUATERNION, F_WRITE_MATRIX, F_WRITE_MATRIX43, F_WRITE_STRING,
    F_WRITE_STRING_Z, F_WRITE, F_WRITE_LINE,
    F_SYNC_UINT8, F_SYNC_INT16, F_SYNC_UINT16, F_SYNC_INT, F_SYNC_UINT, F_SYNC_FLOAT, F_SYNC_VECTOR,
    F_SYNC_QUATERNION, F_SYNC_MATRIX, F_SYNC_STRING_BUF, F_SYNC_BYTES,
    F_READ_VECTOR_ARRAY, F_WRITE_VECTOR_ARRAY, F_SYNC_VECTOR_ARRAY, F_SYNC_FLOAT_PAIR_ARRAY, F_READ_INT16_ARRAY,
    F_WRITE_INT16_ARRAY, F_SYNC_INT16_ARRAY,
);
// Events (after the functions): where the C++ would write past a local buffer (the Rust's is larger, so it does not),
// and the planted read fault's firings (the glue's RUST_VFILE_FAULT).
pub const EV_ADD_PATH_EXT_LONG: usize = F_COUNT;
pub const EV_FIND_EXT_LONG: usize = F_COUNT + 1;
pub const EV_FIND_FILES_NAME_LONG: usize = F_COUNT + 2;
pub const EV_BACKUP_PATH_LONG: usize = F_COUNT + 3;
pub const EV_LAST_EXT_LONG: usize = F_COUNT + 4;
pub const EV_FAULT: usize = F_COUNT + 5;
pub const C_COUNT: usize = F_COUNT + 6;
rs_counters!(rs_vfile_counters, VfileCounters, C_COUNT);
const _: () = assert!(F_COUNT == 113);


// ---- The C++ data (64-bit layouts; the glue asserts the same offsets) -------------------------------------------------

pub const PATH_ANY: i32 = 9999999;
pub const PATH_NONE: i32 = 9999998;
pub const FILE_MAX_PATHS: i32 = 0x200;
pub const FILE_MAX_OPEN: i32 = 4;
pub const FILE_BUFFER_SIZE: i32 = 0x8000;
pub const FILE_READ: u32 = 1;
pub const FILE_WRITE: u32 = 2;
pub const FILE_TEXT: u32 = 0x8000_0000;
pub const FILE_ERR_IO: i32 = -99999;
pub const FILE_ERR_WRITE: i32 = -2;
pub const FILE_ERR_SHORT: i32 = -1;
pub const FILE_ERR_IN_PACK: i32 = -3;
pub const FILE_ERR_NOT_FOUND: i32 = -4;
pub const FILE_ERR_NO_SLOT: i32 = -6;
const IONBF: i32 = 4; // UCRT _IONBF (asserted in the glue)
const FILE_ATTRIBUTE_NORMAL: u32 = 0x80;
const A_RDONLY: u32 = 1;
const A_SUBDIR: u32 = 0x10;
const A_ARCH: u32 = 0x20;

#[repr(C)]
pub struct File {
    pub path_id: i32,
    pub found: u8,
    pub full_path: [u8; 0x103],
    pub packentry: *mut PackfileEntry,
    pub unk10c: u8,
    pub slot: i32,
}
const _: () = assert!(core::mem::size_of::<File>() == 0x118);
const _: () = assert!(core::mem::offset_of!(File, packentry) == 0x108 && core::mem::offset_of!(File, slot) == 0x114);

#[repr(C)]
pub struct FileSlot {
    pub mode: u32,
    pub flags: u32,
    pub version: i32,
    pub error: i32,
    pub pos: i32,
    pub num_ops: i32,
    pub num_bytes: i32,
    pub size: i32,
    pub buf_start: i32,
    pub buf_pos: i32,
    pub buf_len: i32,
    pub buffer: [u8; 0x8000],
    pub fp: *mut c_void,
    pub owner: *mut File,
    pub cipher: [u32; 3],
}
const _: () = assert!(core::mem::size_of::<FileSlot>() == 0x8050);
const _: () = assert!(core::mem::offset_of!(FileSlot, fp) == 0x8030 && core::mem::offset_of!(FileSlot, cipher) == 0x8040);

#[repr(C)]
pub struct PathEntry {
    pub dir: *mut u8,
    pub exts: *mut u8,
}

#[repr(C)]
pub struct PackfileEntry {
    pub hash: i32,
    pub name: *mut u8,
    pub sector: i32,
    pub size: u32,
    pub packfile: *mut Packfile,
    pub hdd_file: *mut c_void,
    pub cd_file: *mut c_void,
}
const _: () = assert!(core::mem::size_of::<PackfileEntry>() == 0x30);

#[repr(C)]
pub struct Packfile {
    pub name: [u8; 0x20],
    pub flags: i32,
    pub unk24: i32,
}

#[repr(C)]
pub struct FileReader {
    pub mode: i32,
    pub file: *mut File,
    pub buffer: *mut u8,
    pub pos: i32,
    pub size: i32,
}
const _: () = assert!(core::mem::size_of::<FileReader>() == 0x20);

#[repr(C)]
pub struct FindNode {
    pub next: *mut FindNode,
    pub prev: *mut FindNode,
    pub name: [u8; 0x28],
    pub attributes: i32,
    pub time: i64,
}
const _: () = assert!(core::mem::size_of::<FindNode>() == 0x48);

/// UCRT's struct _finddata64i32_t (what _finddata_t is on x64).
#[repr(C)]
pub struct FindData {
    pub attrib: u32,
    pub time_create: i64,
    pub time_access: i64,
    pub time_write: i64,
    pub size: u32,
    pub name: [u8; 260],
}
const _: () = assert!(core::mem::size_of::<FindData>() == 296);

#[repr(C)]
pub struct VString {
    pub max_len: i32,
    pub buf: *mut u8,
}

extern "C" {
    static mut file_path_table: [PathEntry; 0x200];
    static mut file_slots: [FileSlot; 4];
    static mut install_path: [u8; 0x100];
    static mut cd_root_path: [u8; 256];
    static mut file_inited: u8;
    static mut vfile_access_level: i32;
    static mut file_root_exts_set: u8;
    static mut file_last_path_id: i32;
    static mut file_last_ext: [u8; 8];
    static mut string_buffer: [u8; 1];
    static mut file_zero_vector: [f32; 3];
    static mut file_identity_quaternion: [f32; 4];
    static mut path_root: i32;

    // The world (modern/rust_vfile.cpp; recorded / replayed in a comparison).
    #[link_name = "fopen"] fn vfile_w_fopen(path: *const u8, mode: *const u8) -> *mut c_void;
    #[link_name = "fclose"] fn vfile_w_fclose(fp: *mut c_void) -> i32;
    #[link_name = "fread"] fn vfile_w_fread(buf: *mut c_void, size: usize, n: usize, fp: *mut c_void) -> usize;
    #[link_name = "fwrite"] fn vfile_w_fwrite(buf: *const c_void, size: usize, n: usize, fp: *mut c_void) -> usize;
    #[link_name = "fseek"] fn vfile_w_fseek(fp: *mut c_void, off: i32, origin: i32) -> i32;
    #[link_name = "setvbuf"] fn vfile_w_setvbuf(fp: *mut c_void, buf: *mut u8, mode: i32, size: usize) -> i32;
    #[link_name = "_fileno"] fn vfile_w_fileno(fp: *mut c_void) -> i32;
    #[link_name = "_filelength"] fn vfile_w_filelength(fd: i32) -> i32;
    fn vfile_w_stat(path: *const u8, st: *mut c_void) -> i32;
    #[link_name = "_findfirst64i32"] fn vfile_w_findfirst(pattern: *const u8, fd: *mut FindData) -> isize;
    #[link_name = "_findnext64i32"] fn vfile_w_findnext(h: isize, fd: *mut FindData) -> i32;
    #[link_name = "_findclose"] fn vfile_w_findclose(h: isize) -> i32;
    #[link_name = "_mkdir"] fn vfile_w_mkdir(path: *const u8) -> i32;
    #[link_name = "_unlink"] fn vfile_w_unlink(path: *const u8) -> i32;
    #[link_name = "rename"] fn vfile_w_rename(from: *const u8, to: *const u8) -> i32;
    #[link_name = "SetFileAttributesA"] fn vfile_w_set_attributes(path: *const u8, a: u32) -> i32;
    #[link_name = "GetFileAttributesA"] fn vfile_w_get_attributes(path: *const u8) -> u32;
    #[link_name = "_getdrive"] fn vfile_w_getdrive() -> i32;
    #[link_name = "_chdrive"] fn vfile_w_chdrive(drive: i32) -> i32;
    #[link_name = "_chdir"] fn vfile_w_chdir(path: *const u8) -> i32;
    fn vfile_w_get_module_file_name(buf: *mut u8, size: u32) -> u32;
    #[link_name = "GetShortPathNameA"] fn vfile_w_get_short_path_name(path: *const u8, buf: *mut u8, size: u32) -> u32;
    #[link_name = "rs_files_packfile_fopen"] fn vfile_w_packfile_fopen(e: *mut PackfileEntry) -> i32;
    fn vfile_w_packfile_fclose(e: *mut PackfileEntry) -> i32;
    #[link_name = "rs_files_packfile_fread"] fn vfile_w_packfile_fread(buf: *mut c_void, size: i32, n: i32, e: *mut PackfileEntry, unused: i32) -> i32;
    #[link_name = "rs_files_packfile_fseek"] fn vfile_w_packfile_fseek(e: *mut PackfileEntry, off: i32, origin: i32) -> i32;
    #[link_name = "rs_files_packfile_fstatus"] fn vfile_w_packfile_fstatus(e: *mut PackfileEntry) -> i32;
    fn vfile_w_progress_update(flags: i32) -> i32;
    #[link_name = "rs_tb_ft_file_open"] fn vfile_w_ft_open(slot: i32, path: *const u8);
    #[link_name = "_Z20modern_ft_file_closei"] fn vfile_w_ft_close(slot: i32);
    #[link_name = "rs_tb_ft_file_write"] fn vfile_w_ft_write(slot: i32, buf: *const c_void, len: i32);

    // Other units (not the world): the game's string helpers, the string pool, the packfile lookup, the cipher, the
    // String class, the defaults' setters, atexit and operator new.
    #[link_name = "rs_parse_strings_strlwr"] fn vfile_strlwr(s: *mut u8) -> *mut u8;
    fn vfile_pool_add(s: *const u8) -> *mut u8;
    fn vfile_pool_add_unique(s: *const u8) -> *mut u8;
    #[link_name = "rs_files_packfile_init"] fn vfile_packfile_init();
    #[link_name = "rs_files_packfile_release_string_pool"] fn vfile_packfile_release_string_pool();
    #[link_name = "rs_engine_misc_lfsr_crypt"] fn vfile_cipher_crypt(cipher: *mut u32, buf: *mut c_void, len: i32);
    #[link_name = "rs_engine_misc_lfsr_get_key"] fn vfile_cipher_get_key(cipher: *mut u32, key: *mut u32);
    #[link_name = "rs_engine_misc_lfsr_set_key"] fn vfile_cipher_set_key(cipher: *mut u32, key: *const u32);
    #[link_name = "rs_parse_strings_String_free"] fn vfile_string_free(s: *mut VString);
    #[link_name = "rs_parse_strings_String_alloc"] fn vfile_string_alloc(s: *mut VString, len: i32);
    #[link_name = "rs_parse_strings_String_assign_cstr"] fn vfile_string_assign(s: *mut VString, cstr: *const u8) -> *mut VString;
    fn vfile_init_defaults();
    fn vfile_atexit_shutdown();
    fn vfile_new_find_node() -> *mut FindNode;

    // The CRT (C locale; the same functions the C++ calls).
    #[link_name = "_stricmp"]
    fn crt_stricmp(a: *const core::ffi::c_char, b: *const core::ffi::c_char) -> i32;
    #[link_name = "_strlwr"]
    fn crt_strlwr(s: *mut core::ffi::c_char) -> *mut core::ffi::c_char;
}
#[inline(always)]
unsafe fn vfile_stristr(s: *const u8, t: *const u8) -> *mut u8 { crate::parse_strings::rs_parse_strings_stristr(s.cast(), t.cast()).cast() }
#[inline(always)]
unsafe fn vfile_packfile_find(path: *const u8) -> *mut PackfileEntry { crate::files::rs_files_packfile_find(path).cast() }
#[inline]
unsafe fn _stricmp(a: *const u8, b: *const u8) -> i32 {
    crt_stricmp(a as *const core::ffi::c_char, b as *const core::ffi::c_char)
}
#[inline]
unsafe fn _strlwr(s: *mut u8) {
    crt_strlwr(s as *mut core::ffi::c_char);
}

// ---- Small helpers: the C string functions over raw pointers ----------------------------------------------------------

#[inline]
unsafe fn strlen(s: *const u8) -> usize {
    let mut n = 0;
    while *s.add(n) != 0 {
        n += 1;
    }
    n
}
#[inline]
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
#[inline]
unsafe fn strcat(d: *mut u8, s: *const u8) {
    strcpy(d.add(strlen(d)), s);
}
unsafe fn strncpy(d: *mut u8, s: *const u8, n: usize) {
    let mut i = 0;
    while i < n && *s.add(i) != 0 {
        *d.add(i) = *s.add(i);
        i += 1;
    }
    while i < n {
        *d.add(i) = 0;
        i += 1;
    }
}
unsafe fn strrchr(s: *const u8, c: u8) -> *mut u8 {
    let mut r: *const u8 = null();
    let mut p = s;
    loop {
        if *p == c {
            r = p;
        }
        if *p == 0 {
            break;
        }
        p = p.add(1);
    }
    r as *mut u8
}
unsafe fn strchr(s: *const u8, c: u8) -> *mut u8 {
    let mut p = s;
    loop {
        if *p == c {
            return p as *mut u8;
        }
        if *p == 0 {
            return null_mut();
        }
        p = p.add(1);
    }
}
unsafe fn strstr(h: *const u8, n: *const u8) -> *const u8 {
    let nl = strlen(n);
    if nl == 0 {
        return h;
    }
    let mut p = h;
    while *p != 0 {
        let mut k = 0;
        while k < nl && *p.add(k) == *n.add(k) {
            k += 1;
        }
        if k == nl {
            return p;
        }
        p = p.add(1);
    }
    null()
}
#[inline]
fn imin(a: i32, b: i32) -> i32 {
    if a < b {
        a
    } else {
        b
    }
}
#[inline]
unsafe fn slot_p(i: i32) -> *mut FileSlot {
    (addr_of_mut!(file_slots) as *mut FileSlot).offset(i as isize)
}
#[inline]
unsafe fn tab(i: i32) -> *mut PathEntry {
    (addr_of_mut!(file_path_table) as *mut PathEntry).offset(i as isize)
}
#[inline]
unsafe fn ip() -> *mut u8 {
    addr_of_mut!(install_path) as *mut u8
}
#[inline]
unsafe fn cdp() -> *mut u8 {
    addr_of_mut!(cd_root_path) as *mut u8
}
static EMPTY: [u8; 1] = [0];
#[inline]
fn empty() -> *mut u8 {
    EMPTY.as_ptr() as *mut u8
}
/// "%d" into p; returns the end.
unsafe fn put_int(mut p: *mut u8, v: i32) -> *mut u8 {
    let mut digits = [0u8; 12];
    let mut n = 0;
    let neg = v < 0;
    let mut u = (v as i64).unsigned_abs();
    loop {
        digits[n] = b'0' + (u % 10) as u8;
        n += 1;
        u /= 10;
        if u == 0 {
            break;
        }
    }
    if neg {
        *p = b'-';
        p = p.add(1);
    }
    while n > 0 {
        n -= 1;
        *p = digits[n];
        p = p.add(1);
    }
    p
}
unsafe fn put_str(mut p: *mut u8, s: &[u8]) -> *mut u8 {
    for &c in s {
        *p = c;
        p = p.add(1);
    }
    p
}

// ==== unnamed_vfile_0x5128b0.cpp: the free functions ===================================================================

unsafe fn file_get_full_dir(path_id: i32, out: *mut u8) -> *mut u8 {
    strcpy(out, ip());
    if path_id != 0 {
        strcat(out, (*tab(path_id)).dir);
    } else {
        *out.offset(strlen(out) as isize - 1) = 0;
    }
    out
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_file_get_full_dir(path_id: i32, out: *mut u8) -> *mut u8 {
    count(F_FILE_GET_FULL_DIR);
    file_get_full_dir(path_id, out)
}

unsafe fn make_path_from(root: *const u8, path_id: i32, name: *const u8, out: *mut u8) -> *mut u8 {
    if !file_path_id_valid(path_id) {
        return null_mut();
    }
    if strlen(root) >= 0x100 {
        return null_mut();
    }
    strcpy(out, root);
    if path_id != 0 {
        strcat(out, (*tab(path_id)).dir);
        strcat(out, b"\\\0".as_ptr());
    }
    if !name.is_null() {
        strcat(out, name);
    }
    out
}
unsafe fn file_make_path(path_id: i32, name: *const u8, out: *mut u8) -> *mut u8 {
    make_path_from(ip(), path_id, name, out)
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_file_make_path(path_id: i32, name: *const u8, out: *mut u8) -> *mut u8 {
    count(F_FILE_MAKE_PATH);
    file_make_path(path_id, name, out)
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_file_make_cd_path(path_id: i32, name: *const u8, out: *mut u8) -> *mut u8 {
    count(F_FILE_MAKE_CD_PATH);
    make_path_from(cdp(), path_id, name, out)
}

unsafe fn file_path_id_valid(path_id: i32) -> bool {
    if path_id == PATH_ANY {
        return true;
    }
    path_id >= 0 && path_id < FILE_MAX_PATHS && (path_id <= 0 || !(*tab(path_id)).dir.is_null())
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_file_path_id_valid(path_id: i32) -> bool {
    count(F_FILE_PATH_ID_VALID);
    file_path_id_valid(path_id)
}

#[no_mangle]
pub unsafe extern "C" fn rs_vfile_file_shutdown() {
    count(F_FILE_SHUTDOWN);
    for i in 0..FILE_MAX_OPEN {
        if (*slot_p(i)).mode != 0 {
            file_close((*slot_p(i)).owner);
        }
    }
    for i in 0..FILE_MAX_PATHS {
        (*tab(i)).dir = null_mut();
        (*tab(i)).exts = null_mut();
    }
    vfile_packfile_release_string_pool();
    *ip() = 0;
    *cdp() = 0;
    file_inited = 0;
}

#[no_mangle]
pub unsafe extern "C" fn rs_vfile_file_init(path: *const u8, use_packfiles: i32) {
    count(F_FILE_INIT);
    let mut exe_path = [0u8; 256];
    let ipp = ip();
    *ipp = 0;
    if !path.is_null() {
        strcpy(ipp, path);
        let len = strlen(ipp) as isize;
        if *ipp.offset(len - 1) != b'\\' {
            *ipp.offset(len) = b'\\';
            *ipp.offset(len + 1) = 0;
        }
    } else {
        vfile_w_get_module_file_name(exe_path.as_mut_ptr(), 255);
        strcpy(ipp, exe_path.as_ptr());
        *strrchr(ipp, b'\\').add(1) = 0;
    }
    // FIXED_BUILD: C310 LongInstallPath (the 8.3 form of a path of 64 characters or more).
    let path_len = strlen(ipp) as u32;
    if path_len >= 64 {
        let mut short_path = [0u8; 260];
        let mut n = vfile_w_get_short_path_name(ipp, short_path.as_mut_ptr(), 260);
        if n != 0 && n < 260 - 1 && n < path_len {
            if short_path[(n - 1) as usize] != b'\\' {
                short_path[n as usize] = b'\\';
                n += 1;
                short_path[n as usize] = 0;
            }
            core::ptr::copy_nonoverlapping(short_path.as_ptr(), ipp, (n + 1) as usize);
        }
    }
    vfile_init_defaults();
    file_inited = 1;
    if use_packfiles != 0 {
        vfile_packfile_init();
        crate::mods::game::start();
    }
    vfile_atexit_shutdown();
}

#[no_mangle]
pub unsafe extern "C" fn rs_vfile_file_add_path(dir: *const u8, exts: *const u8) -> i32 {
    count(F_FILE_ADD_PATH);
    // ext is 8 bytes in the C++ (a longer extension overflows it; the result of its only use is dropped): larger
    // here, counted.
    let mut ext = [0u8; 512];
    let mut dir_buf = [0u8; 256];
    let mut exts_buf = [0u8; 256];
    let mut free_id = -1;
    // The C++ overruns its two buffers (round 20: a mod's table can name any folder): no path, as when the table is full.
    if strlen(dir) >= 256 || strlen(exts) >= 255 {
        return -1;
    }
    strcpy(dir_buf.as_mut_ptr(), dir);
    strcpy(exts_buf.as_mut_ptr(), exts);
    vfile_strlwr(dir_buf.as_mut_ptr());
    vfile_strlwr(exts_buf.as_mut_ptr());
    if strlen(exts_buf.as_ptr()) != 0 {
        strcat(exts_buf.as_mut_ptr(), b" \0".as_ptr());
    }
    let len = strlen(dir_buf.as_ptr()) as i32;
    for i in 0..len {
        let c = dir_buf[i as usize];
        if c == b'/' || c == b'\\' {
            dir_buf[i as usize] = b'\\';
        }
    }
    if strlen(dir_buf.as_ptr()) == 0 {
        (*tab(0)).exts = vfile_pool_add(exts_buf.as_ptr());
        file_root_exts_set = 1;
        return 0;
    }
    for i in 1..FILE_MAX_PATHS {
        let t = tab(i);
        if (*t).dir.is_null() && free_id < 0 {
            free_id = i;
        }
        if !(*t).dir.is_null() && _stricmp((*t).dir, dir_buf.as_ptr()) == 0 {
            let mut s = exts;
            while !s.is_null() {
                let next = strstr(s, b" .\0".as_ptr());
                if !next.is_null() {
                    let k = next.offset_from(s) as usize;
                    if k >= 8 {
                        count(EV_ADD_PATH_EXT_LONG);
                    }
                    strncpy(ext.as_mut_ptr(), s, k);
                    ext[k] = 0;
                    s = next.add(1);
                } else {
                    if strlen(s) >= 8 {
                        count(EV_ADD_PATH_EXT_LONG);
                    }
                    strcpy(ext.as_mut_ptr(), s);
                    s = null();
                }
                vfile_stristr((*t).exts, ext.as_ptr());
            }
            return i;
        }
    }
    if free_id < 0 {
        return -1;
    }
    (*tab(free_id)).dir = vfile_pool_add_unique(dir_buf.as_ptr());
    (*tab(free_id)).exts = vfile_pool_add_unique(exts_buf.as_ptr());
    free_id
}

#[no_mangle]
pub unsafe extern "C" fn rs_vfile_file_remove_path(path_id: i32) {
    count(F_FILE_REMOVE_PATH);
    (*tab(path_id)).dir = null_mut();
    (*tab(path_id)).exts = null_mut();
}

unsafe fn file_strip_ext(out: *mut u8, name: *const u8) {
    let dot = strrchr(name, b'.');
    if dot.is_null() {
        strcpy(out, name);
        return;
    }
    let k = (dot as *const u8).offset_from(name) as usize;
    core::ptr::copy(name, out, k);
    *out.add(k) = 0;
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_file_change_ext(out: *mut u8, name: *const u8, ext: *const u8) {
    count(F_FILE_CHANGE_EXT);
    file_strip_ext(out, name);
    if *ext != b'.' {
        strcat(out, b".\0".as_ptr());
    }
    strcat(out, ext);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_file_strip_ext(out: *mut u8, name: *const u8) {
    count(F_FILE_STRIP_EXT);
    file_strip_ext(out, name);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_file_get_filename(out: *mut u8, path: *const u8) {
    count(F_FILE_GET_FILENAME);
    let p = strrchr(path, b'\\');
    if p.is_null() {
        strcpy(out, path);
    } else {
        strcpy(out, p.add(1));
    }
}
unsafe fn file_get_ext(name: *const u8) -> *mut u8 {
    let dot = strrchr(name, b'.');
    if dot.is_null() {
        empty()
    } else {
        dot
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_file_get_ext(name: *const u8) -> *mut u8 {
    count(F_FILE_GET_EXT);
    file_get_ext(name)
}

unsafe fn file_make_dirs(path: *const u8) -> i32 {
    let mut buf = [0u8; 256];
    strcpy(buf.as_mut_ptr(), path);
    let p = strrchr(buf.as_ptr(), b'\\');
    if !p.is_null() {
        *p = 0;
        let r = file_make_dirs(buf.as_ptr());
        if r != 0 {
            return r;
        }
    }
    vfile_w_mkdir(path);
    0
}
unsafe fn file_make_path_dirs(path_id: i32) -> i32 {
    let mut dir = [0u8; 256];
    file_make_dirs(file_get_full_dir(path_id, dir.as_mut_ptr()))
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_file_make_path_dirs(path_id: i32) -> i32 {
    count(F_FILE_MAKE_PATH_DIRS);
    file_make_path_dirs(path_id)
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_file_make_dirs(path: *const u8) -> i32 {
    count(F_FILE_MAKE_DIRS);
    file_make_dirs(path)
}

unsafe fn access_level_line(word: &[u8], level: i32) {
    let mut p = addr_of_mut!(string_buffer) as *mut u8;
    p = put_str(p, b"Group file access ");
    p = put_str(p, word);
    p = put_str(p, b" to level ");
    p = put_int(p, level);
    p = put_str(p, b".\n");
    *p = 0;
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_vfile_raise_access_level() {
    count(F_VFILE_RAISE);
    vfile_access_level = vfile_access_level.wrapping_add(1);
    access_level_line(b"raised", vfile_access_level);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_vfile_lower_access_level() {
    count(F_VFILE_LOWER);
    vfile_access_level = vfile_access_level.wrapping_sub(1);
    access_level_line(b"lowered", vfile_access_level);
}

#[no_mangle]
pub unsafe extern "C" fn rs_vfile_file_find_files(
    list: *mut FindNode,
    path_id: i32,
    pattern: *const u8,
    flags: i32,
    callback: Option<unsafe extern "C" fn(*mut FindNode) -> bool>,
) {
    count(F_FILE_FIND_FILES);
    // entry is a 0x48-byte node in the C++; its name (40 bytes) overflows for a longer file name. Here it sits at the
    // start of a larger buffer, so a long name runs into attributes and time (then overwritten), as in the C++, but no
    // further. Counted.
    #[repr(C, align(8))]
    struct Big([u8; 0x48 + 320]);
    let mut big = Big([0; 0x48 + 320]);
    let entry = big.0.as_mut_ptr() as *mut FindNode;
    let mut base = [0u8; 320];
    let mut fd: FindData = core::mem::zeroed();
    let mut path = [0u8; 256];
    let head = list;
    (*list).next = head;
    (*list).prev = head;
    file_make_path(path_id, pattern, path.as_mut_ptr());
    let handle = vfile_w_findfirst(path.as_ptr(), &mut fd);
    if handle == -1 {
        return;
    }
    loop {
        'body: {
            if fd.attrib & A_SUBDIR != 0 {
                break 'body;
            }
            let name_p = addr_of_mut!((*entry).name) as *mut u8;
            if flags & 4 != 0 {
                if strlen(fd.name.as_ptr()) >= 0x28 {
                    count(EV_FIND_FILES_NAME_LONG);
                }
                strcpy(name_p, fd.name.as_ptr());
            } else {
                file_strip_ext(base.as_mut_ptr(), fd.name.as_ptr());
                if strlen(base.as_ptr()) >= 0x28 {
                    count(EV_FIND_FILES_NAME_LONG);
                }
                strcpy(name_p, base.as_ptr());
            }
            (*entry).time = fd.time_write;
            (*entry).attributes = 0;
            if fd.attrib & A_RDONLY != 0 {
                (*entry).attributes = 2;
            }
            if fd.attrib & A_ARCH != 0 {
                (*entry).attributes |= 4;
            }
            if let Some(cb) = callback {
                if !cb(entry) {
                    break 'body;
                }
            }
            let node = vfile_new_find_node();
            core::ptr::copy_nonoverlapping(entry as *const FindNode, node, 1);
            let mut p = (*list).next;
            if p != head && (flags & 3) != 0 {
                if flags & 1 != 0 {
                    p = (*list).next;
                    while p != head {
                        if _stricmp((*p).name.as_ptr(), (*node).name.as_ptr()) >= 0 {
                            break;
                        }
                        p = (*p).next;
                    }
                } else {
                    p = (*list).next;
                    while p != head {
                        if (*p).time < (*node).time {
                            break;
                        }
                        p = (*p).next;
                    }
                }
                if p != head {
                    let prev = (*p).prev;
                    (*p).prev = node;
                    (*node).prev = prev;
                    (*prev).next = node;
                    (*node).next = p;
                    break 'body;
                }
            }
            let last = (*list).prev;
            (*node).next = head;
            (*node).prev = last;
            (*list).prev = node;
            (*last).next = node;
        }
        if vfile_w_findnext(handle, &mut fd) != 0 {
            break;
        }
    }
    vfile_w_findclose(handle);
}

unsafe fn file_exists_on_disk(name: *const u8, path_id: i32) -> bool {
    let mut path = [0u8; 512];
    if path_id == PATH_ANY || path_id == PATH_NONE {
        return false;
    }
    file_make_path(path_id, name, path.as_mut_ptr());
    vfile_w_stat(path.as_ptr(), null_mut()) == 0
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_file_exists_on_disk(name: *const u8, path_id: i32) -> bool {
    count(F_FILE_EXISTS_ON_DISK);
    file_exists_on_disk(name, path_id)
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_file_delete(name: *const u8, path_id: i32) -> bool {
    count(F_FILE_DELETE);
    let mut path = [0u8; 512];
    if !file_exists_on_disk(name, path_id) {
        return false;
    }
    file_make_path(path_id, name, path.as_mut_ptr());
    vfile_w_set_attributes(path.as_ptr(), FILE_ATTRIBUTE_NORMAL);
    vfile_w_unlink(path.as_ptr()) == 0
}

/// file_delete_small_files (0x5137e0; round 15, retire_b): deletes the files under 10 bytes that match. Called by the
/// multiplayer chat only. The glue defines the public name over it in a --retire vfile build; every other build keeps the
/// C++ body. The C++'s File local, constructed and destroyed but never used, is left out. No counter: the glue's
/// function list (F_COUNT) stays that of the 113 functions of round 7.
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_file_delete_small_files(pattern: *const u8, path_id: i32) {
    let mut fd: FindData = core::mem::zeroed();
    let mut path = [0u8; 512];
    file_make_path(path_id, pattern, path.as_mut_ptr());
    let handle = vfile_w_findfirst(path.as_ptr(), &mut fd);
    if handle == -1 {
        return;
    }
    loop {
        if fd.attrib & A_SUBDIR == 0 && fd.size < 10 {
            rs_vfile_file_delete(fd.name.as_ptr(), path_id);
        }
        if vfile_w_findnext(handle, &mut fd) != 0 {
            break;
        }
    }
    vfile_w_findclose(handle);
}

unsafe fn file_chdrive(drive: i32) -> bool {
    vfile_w_chdrive(drive) == 0
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_file_chdrive(drive: i32) -> bool {
    count(F_FILE_CHDRIVE);
    file_chdrive(drive)
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_file_chdir(path: *const u8) -> i32 {
    count(F_FILE_CHDIR);
    // One zero byte before buf: the C++ reads buf[-1] (another local) for a path that starts with ':' (notes).
    let mut store = [0u8; 257];
    let buf = store.as_mut_ptr().add(1);
    strcpy(buf, path);
    _strlwr(buf);
    let drive = vfile_w_getdrive();
    let colon = strchr(buf, b':');
    let mut p: *const u8;
    if !colon.is_null() {
        let c = *colon.sub(1) as i8 as i32;
        if !file_chdrive(c - b'a' as i32 + 1) {
            return 1;
        }
        p = colon.add(1);
    } else {
        p = buf;
    }
    let root = *b"\\.\0";
    if *p == 0 {
        p = root.as_ptr();
    }
    if vfile_w_chdir(p) != 0 {
        file_chdrive(drive);
        return 2;
    }
    0
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_file_set_cd_root(path: *const u8) {
    count(F_FILE_SET_CD_ROOT);
    if !path.is_null() {
        strcpy(cdp(), path);
    }
}

// ==== FileReader =======================================================================================================

#[no_mangle]
pub unsafe extern "C" fn rs_vfile_FileReader_attach_memory(r: *mut FileReader, buf: *mut c_void, size: i32) {
    count(F_FR_ATTACH_MEMORY);
    (*r).mode = 1;
    (*r).buffer = buf as *mut u8;
    (*r).size = size;
    (*r).pos = 0;
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_FileReader_attach_file(r: *mut FileReader, f: *mut File) {
    count(F_FR_ATTACH_FILE);
    (*r).mode = 0;
    (*r).file = f;
    (*r).buffer = null_mut();
    (*r).size = -1;
    (*r).pos = 0;
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_FileReader_tell(r: *mut FileReader) -> i32 {
    count(F_FR_TELL);
    if (*r).mode != 0 {
        return (*r).pos;
    }
    file_tell((*r).file)
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_FileReader_seek(r: *mut FileReader, offset: i32, origin: i32) -> i32 {
    count(F_FR_SEEK);
    if (*r).mode != 0 {
        match origin {
            0 => {
                if offset > 0 && offset < (*r).size {
                    (*r).pos = offset;
                    return 0;
                }
            }
            1 => {
                if offset > 0 && offset.wrapping_add((*r).pos) < (*r).size {
                    (*r).pos = offset.wrapping_add((*r).pos);
                    return 0;
                }
            }
            2 => {
                if offset > 0 && (*r).pos.wrapping_sub(offset) >= 0 {
                    (*r).pos = (*r).pos.wrapping_sub(offset);
                    return 0;
                }
            }
            _ => {}
        }
        return -1;
    }
    file_seek((*r).file, offset, origin)
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_FileReader_eof(r: *mut FileReader) -> i32 {
    count(F_FR_EOF);
    if (*r).mode != 0 {
        return ((*r).pos >= (*r).size) as i32;
    }
    file_eof((*r).file) as i32
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_FileReader_error(r: *mut FileReader) -> i32 {
    count(F_FR_ERROR);
    if (*r).mode != 0 {
        return 0;
    }
    file_error((*r).file)
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_FileReader_read(r: *mut FileReader, buf: *mut c_void, len: i32) -> i32 {
    count(F_FR_READ);
    if (*r).mode != 0 {
        if (*r).pos.wrapping_add(len) >= (*r).size {
            return 0;
        }
        core::ptr::copy((*r).buffer.offset((*r).pos as isize), buf as *mut u8, len as usize);
        (*r).pos = (*r).pos.wrapping_add(len);
        return len;
    }
    file_read((*r).file, buf, len, 0, 0)
}
/// The memory reads of the typed FileReader readers: `n` bytes at pos, if pos + n stays below size.
#[inline]
unsafe fn fr_mem<T: Copy>(r: *mut FileReader, n: i32) -> Option<T> {
    if (*r).pos.wrapping_add(n) >= (*r).size {
        return None;
    }
    let v = core::ptr::read_unaligned((*r).buffer.offset((*r).pos as isize) as *const T);
    (*r).pos = (*r).pos.wrapping_add(n);
    Some(v)
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_FileReader_read_int(r: *mut FileReader) -> i32 {
    count(F_FR_READ_INT);
    if (*r).mode != 0 {
        return fr_mem::<i32>(r, 4).unwrap_or(0);
    }
    file_read_int((*r).file, 0, 0)
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_FileReader_read_float(r: *mut FileReader) -> f32 {
    count(F_FR_READ_FLOAT);
    if (*r).mode != 0 {
        return fr_mem::<f32>(r, 4).unwrap_or(0.0);
    }
    file_read_float((*r).file, 0, 0.0)
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_FileReader_read_int16(r: *mut FileReader) -> i16 {
    count(F_FR_READ_INT16);
    if (*r).mode != 0 {
        return fr_mem::<i16>(r, 2).unwrap_or(0);
    }
    file_read_int16((*r).file, 0, 0)
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_FileReader_read_uint16(r: *mut FileReader) -> u16 {
    count(F_FR_READ_UINT16);
    if (*r).mode != 0 {
        return fr_mem::<u16>(r, 2).unwrap_or(0);
    }
    file_read_uint16((*r).file, 0, 0)
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_FileReader_read_int8(r: *mut FileReader) -> i8 {
    count(F_FR_READ_INT8);
    if (*r).mode != 0 {
        return fr_mem::<i8>(r, 1).unwrap_or(0);
    }
    file_read_int8((*r).file, 0, 0)
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_FileReader_read_uint8(r: *mut FileReader) -> u8 {
    count(F_FR_READ_UINT8);
    if (*r).mode != 0 {
        return fr_mem::<u8>(r, 1).unwrap_or(0);
    }
    file_read_uint8((*r).file, 0, 0)
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_FileReader_read_vector(r: *mut FileReader, out: *mut f32) {
    count(F_FR_READ_VECTOR);
    if (*r).mode != 0 {
        if (*r).pos.wrapping_add(12) >= (*r).size {
            return;
        }
        for k in 0..3 {
            *out.add(k) = core::ptr::read_unaligned((*r).buffer.offset((*r).pos as isize) as *const f32);
            (*r).pos = (*r).pos.wrapping_add(4);
        }
        return;
    }
    file_read_vector((*r).file, out, 0, addr_of!(file_zero_vector) as *const f32);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_FileReader_read_quaternion(r: *mut FileReader, out: *mut f32) {
    count(F_FR_READ_QUATERNION);
    if (*r).mode != 0 {
        if (*r).pos.wrapping_add(16) >= (*r).size {
            return;
        }
        for k in 0..4 {
            *out.add(k) = core::ptr::read_unaligned((*r).buffer.offset((*r).pos as isize) as *const f32);
            (*r).pos = (*r).pos.wrapping_add(4);
        }
        return;
    }
    file_read_quaternion((*r).file, out, 0, addr_of!(file_identity_quaternion) as *const f32);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_FileReader_read_string(r: *mut FileReader, buf: *mut u8, max: i32) {
    count(F_FR_READ_STRING);
    if (*r).mode != 0 {
        let mut i: i32 = 0;
        loop {
            if (*r).pos >= (*r).size {
                break;
            }
            let c = *(*r).buffer.offset((*r).pos as isize) as i32;
            (*r).pos += 1;
            if c == 0 {
                break;
            }
            if i < max {
                *buf.offset(i as isize) = c as u8;
                i += 1;
            }
        }
        *buf.offset(i as isize) = 0;
        return;
    }
    file_read_string((*r).file, buf, max, 0, null());
}

// ==== File (unnamed_vfile_0x5128b0.cpp) ================================================================================

unsafe fn find_at(f: *mut File, path: *const u8, entry: *mut *mut PackfileEntry, use_packfiles: bool) -> bool {
    *entry = null_mut();
    if vfile_w_stat(path, null_mut()) == 0 {
        (*f).found = 1;
        return true;
    }
    if use_packfiles {
        *entry = vfile_packfile_find(path);
        if !(*entry).is_null() {
            (*f).found = 1;
            return true;
        }
    }
    false
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_find_at(f: *mut File, path: *const u8, entry: *mut *mut PackfileEntry, up: bool) -> bool {
    count(F_FIND_AT);
    find_at(f, path, entry, up)
}
unsafe fn find_in_path(f: *mut File, name: *const u8, path_id: i32, entry: *mut *mut PackfileEntry, up: bool) -> bool {
    (*f).path_id = path_id;
    make_full_path(f, name, path_id) && find_at(f, (*f).full_path.as_ptr(), entry, up)
}
/// file_make_path into full_path, which the C++ writes past the end for a long name (from a table; a mod's can hold any): then it is "", a path no
/// file has, and false. (An id without a folder leaves full_path as it is, as in the C++.)
unsafe fn make_full_path(f: *mut File, name: *const u8, path_id: i32) -> bool {
    let fp = (*f).full_path.as_mut_ptr();
    let dir = if path_id > 0 && file_path_id_valid(path_id) && path_id != PATH_ANY { strlen((*tab(path_id)).dir) + 1 } else { 0 };
    if strlen(ip()) + dir + strlen(name) >= (*f).full_path.len() {
        *fp = 0;
        return false;
    }
    file_make_path(path_id, name, fp);
    true
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_find_in_path(
    f: *mut File,
    name: *const u8,
    path_id: i32,
    entry: *mut *mut PackfileEntry,
    up: bool,
) -> bool {
    count(F_FIND_IN_PATH);
    find_in_path(f, name, path_id, entry, up)
}
unsafe fn is_absolute_path(name: *const u8) -> bool {
    *name.add(1) == b':' || *name == b'/' || *name == b'\\'
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_is_absolute_path(_f: *mut File, name: *const u8) -> bool {
    count(F_IS_ABSOLUTE_PATH);
    is_absolute_path(name)
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_get_packfile_path(f: *mut File, out: *mut u8, offset: *mut i32, max: i32) -> bool {
    count(F_GET_PACKFILE_PATH);
    let mut buf = [0u8; 512];
    let e = (*f).packentry;
    if e.is_null() {
        return false;
    }
    match crate::mods::game::archive_path((*(*e).packfile).flags, (*(*e).packfile).unk24) {
        Some(p) => strcpy(buf.as_mut_ptr(), p),
        None => {
            strcpy(buf.as_mut_ptr(), ip());
            strcat(buf.as_mut_ptr(), (*(*e).packfile).name.as_ptr());
        }
    }
    if strlen(buf.as_ptr()) as u32 > (max.wrapping_sub(1)) as u32 {
        return false;
    }
    strcpy(out, buf.as_ptr());
    *offset = (*e).sector << 11;
    true
}
unsafe fn find_free_slot() -> i32 {
    for i in 0..FILE_MAX_OPEN {
        if (*slot_p(i)).mode == 0 {
            return i;
        }
    }
    -1
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_find_free_slot(_f: *mut File) -> i32 {
    count(F_FIND_FREE_SLOT);
    find_free_slot()
}
#[inline]
unsafe fn check_flags(f: *mut File, mask: i32) -> i32 {
    ((*slot_p((*f).slot)).mode & mask as u32) as i32
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_check_flags(f: *mut File, mask: i32) -> i32 {
    count(F_CHECK_FLAGS);
    check_flags(f, mask)
}
#[inline]
unsafe fn check_version(f: *mut File, min_ver: i32) -> bool {
    (*slot_p((*f).slot)).version >= min_ver
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_check_version(f: *mut File, min_ver: i32) -> bool {
    count(F_CHECK_VERSION);
    check_version(f, min_ver)
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_get_version(f: *mut File) -> i32 {
    count(F_GET_VERSION);
    (*slot_p((*f).slot)).version
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_set_version(f: *mut File, ver: i32) {
    count(F_SET_VERSION);
    (*slot_p((*f).slot)).version = ver;
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_get_full_path(f: *mut File) -> *mut u8 {
    count(F_GET_FULL_PATH);
    (*f).full_path.as_mut_ptr()
}

unsafe fn file_find(f: *mut File, name: *const u8, path_id: i32) -> bool {
    let found = mod_find(f, name) || disk_find(f, name, path_id);
    traced(f, name, found)
}
#[inline]
unsafe fn traced(f: *mut File, name: *const u8, found: bool) -> bool {
    if OPEN_TRACE && !name.is_null() {
        open_trace(b"find ", name, if found { (*f).full_path.as_ptr() } else { c"-".as_ptr().cast() }, if found { (*f).packentry } else { null_mut() });
    }
    found
}
/// A mod's file of this name (mods/game.rs), whatever the path asked for: every place that reads a file of the game comes through here. An absolute
/// path, and a file that is written, deleted or renamed, is looked for on the disk alone (disk_find).
unsafe fn mod_find(f: *mut File, name: *const u8) -> bool {
    if !crate::mods::game::on() || name.is_null() || *name == 0 || is_absolute_path(name) {
        return false;
    }
    let Some((path, entry)) = crate::mods::game::find(name) else { return false };
    strcpy((*f).full_path.as_mut_ptr(), path);
    (*f).packentry = entry.cast();
    // as for a file found in the game's archives
    (*f).path_id = 0;
    (*f).found = 1;
    (*f).unk10c = 0;
    true
}
unsafe fn disk_find(f: *mut File, name: *const u8, path_id: i32) -> bool {
    // ext is 16 bytes in the C++ (an extension of 15 or more characters overflows it): larger here, counted. Zeroed:
    // the settle site (an explicit path id that fails reads it unwritten in the C++ original).
    let mut ext = [0u8; 0x120];
    if name.is_null() || *name == 0 {
        return false;
    }
    (*f).found = 0;
    (*f).unk10c = 0;
    let fp = (*f).full_path.as_mut_ptr();
    let pe = addr_of_mut!((*f).packentry);
    if strlen(name) >= (*f).full_path.len() {
        *fp = 0;
        *pe = null_mut();
        return false;
    }
    if is_absolute_path(name) {
        strcpy(fp, name);
        (*f).path_id = -1;
        return find_at(f, fp, pe, false);
    }
    if path_id != PATH_ANY {
        (*f).path_id = path_id;
        if path_id == path_root {
            if find_in_path(f, name, path_id, pe, true) {
                return true;
            }
        } else if find_in_path(f, name, path_id, pe, false) {
            return true;
        }
    } else {
        strcpy(fp, name);
        _strlwr(fp);
        ext[0] = 0;
        let dot = strrchr(fp, b'.');
        if !dot.is_null() {
            if strlen(dot) >= 15 {
                count(EV_FIND_EXT_LONG);
            }
            strcpy(ext.as_mut_ptr(), dot);
            strcat(ext.as_mut_ptr(), b" \0".as_ptr());
        }
        for i in 0..FILE_MAX_PATHS {
            if file_path_id_valid(i)
                && !vfile_stristr((*tab(i)).exts, ext.as_ptr()).is_null()
                && find_in_path(f, name, i, pe, false)
            {
                return true;
            }
        }
    }
    if find_in_path(f, name, 0, pe, true) {
        return true;
    }
    let mut found_i = -1;
    for i in 0..FILE_MAX_PATHS {
        if file_path_id_valid(i) && !vfile_stristr((*tab(i)).exts, ext.as_ptr()).is_null() {
            found_i = i;
            break;
        }
    }
    if found_i < 0 {
        (*f).path_id = 0;
    } else {
        (*f).path_id = found_i;
        if found_i >= FILE_MAX_PATHS {
            (*f).path_id = 0;
        }
    }
    make_full_path(f, name, (*f).path_id);
    (*f).unk10c = 0;
    false
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_find(f: *mut File, name: *const u8, path_id: i32) -> bool {
    count(F_FIND);
    file_find(f, name, path_id)
}

/// [Debug] OpenTrace=<file beside the exe> (round 20, r20-mods.md): one line per file looked for and per file opened, in order: what FileTrace
/// (written files and parsed tables) does not show.
#[cold]
unsafe fn open_trace(what: &[u8], name: *const u8, found: *const u8, entry: *mut PackfileEntry) {
    static mut OUT: *mut c_void = null_mut();
    static mut STATE: i32 = 0;
    if STATE == 0 {
        STATE = -1;
        let mut file = [0u8; 64];
        crate::host_api::ini_str(c"Debug".as_ptr(), c"OpenTrace".as_ptr(), c"".as_ptr(), file.as_mut_ptr().cast(), 64);
        if file[0] != 0 {
            let mut path = [0u8; 400];
            strcpy(path.as_mut_ptr(), ip());
            strcat(path.as_mut_ptr(), file.as_ptr());
            OUT = vfile_w_fopen(path.as_ptr(), b"wb\0".as_ptr());
            STATE = if OUT.is_null() { -1 } else { 1 };
        }
        OPEN_TRACE = STATE > 0;
    }
    if STATE < 0 {
        return;
    }
    let mut line = [0u8; 1200];
    let mut p = put_str(line.as_mut_ptr(), what);
    let short = |s: *const u8| core::slice::from_raw_parts(s, strlen(s).min(400));
    p = put_str(p, short(name));
    p = put_str(p, b" -> ");
    // the path without the game's folder
    let root = strlen(ip());
    let inside = strlen(found) >= root && (0..root).all(|i| *found.add(i) == *ip().add(i));
    p = put_str(p, short(if inside { found.add(root) } else { found }));
    if !entry.is_null() {
        p = put_str(p, b" in ");
        p = put_str(p, short((*(*entry).packfile).name.as_ptr()));
    }
    p = put_str(p, b"\n");
    vfile_w_fwrite(line.as_ptr().cast(), 1, p.offset_from(line.as_ptr()) as usize, OUT);
}
/// True until the first call has read the setting, then only with the trace on.
static mut OPEN_TRACE: bool = true;

unsafe fn open_found(f: *mut File, mode: u32) -> i32 {
    if mode & FILE_WRITE != 0 {
        let s = find_free_slot();
        if s < 0 {
            return FILE_ERR_NO_SLOT;
        }
        let fs = slot_p(s);
        let fmode: &[u8] = if mode & FILE_TEXT == 0 { b"wb\0" } else { b"wt\0" };
        if (*f).path_id > 0 {
            file_make_path_dirs((*f).path_id);
        }
        (*fs).fp = vfile_w_fopen((*f).full_path.as_ptr(), fmode.as_ptr());
        if (*fs).fp.is_null() {
            return FILE_ERR_IO;
        }
        // EDITOR_FIX: (new, round 17, r17-edbug1.md) a file written on disk is not the one of the same name in a .vpp: with that entry left
        // here File::close closed the entry and never the file, so a saved script stayed cut at a multiple of 4096 bytes until the game ended
        (*f).packentry = null_mut();
        (*f).slot = s;
        (*fs).mode = mode;
        (*fs).flags = 0;
        (*fs).error = 0;
        (*fs).version = 0;
        (*fs).pos = 0;
        (*fs).owner = f;
        (*fs).num_bytes = 0;
        (*fs).num_ops = 0;
        (*f).found = 1;
        (*fs).size = 0;
        vfile_w_ft_open(s, (*f).full_path.as_ptr());
        return 0;
    }
    if (*f).found == 0 {
        return FILE_ERR_NOT_FOUND;
    }
    let s = find_free_slot();
    if s < 0 {
        return FILE_ERR_NO_SLOT;
    }
    let fs = slot_p(s);
    (*fs).fp = null_mut();
    if !(*f).packentry.is_null() {
        if vfile_w_packfile_fopen((*f).packentry) == 0 {
            return FILE_ERR_IO;
        }
        (*fs).size = (*(*f).packentry).size as i32;
    } else {
        (*fs).fp = vfile_w_fopen((*f).full_path.as_ptr(), b"rb\0".as_ptr());
        if (*fs).fp.is_null() {
            return FILE_ERR_IO;
        }
        (*fs).size = vfile_w_filelength(vfile_w_fileno((*fs).fp));
    }
    if !(*fs).fp.is_null() {
        vfile_w_setvbuf((*fs).fp, null_mut(), IONBF, 0);
    }
    (*fs).mode = mode;
    (*fs).flags = 0;
    (*fs).error = 0;
    (*fs).version = 0;
    (*fs).pos = 0;
    (*fs).owner = f;
    (*fs).num_bytes = 0;
    (*fs).num_ops = 0;
    (*fs).buf_len = 0;
    (*fs).buf_pos = 0;
    (*f).slot = s;
    (*fs).buf_start = -1;
    if OPEN_TRACE {
        open_trace(b"open ", (*f).full_path.as_ptr(), (*f).full_path.as_ptr(), (*f).packentry);
    }
    vfile_w_progress_update(1);
    0
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_open_found(f: *mut File, mode: i32) -> i32 {
    count(F_OPEN_FOUND);
    open_found(f, mode as u32)
}
unsafe fn last_ext_copy(ext: *const u8) {
    if strlen(ext) >= 8 {
        count(EV_LAST_EXT_LONG);
    }
    // The C++'s strcpy into the 8-byte array runs past its end for a longer extension; here it is cut (round 20: a mod's table can name any file).
    strncpy(addr_of_mut!(file_last_ext) as *mut u8, ext, 7);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_open(f: *mut File, name: *const u8, mode: i32, path_id: i32) -> i32 {
    count(F_OPEN);
    let ext = file_get_ext(name);
    let writing = mode as u32 & FILE_WRITE != 0;
    if !writing && mod_find(f, name) {
        traced(f, name, true);
        return open_found(f, mode as u32);
    }
    let find = |path_id| if writing { traced(f, name, disk_find(f, name, path_id)) } else { file_find(f, name, path_id) };
    if path_id != PATH_ANY && find(path_id) {
        last_ext_copy(ext);
        return open_found(f, mode as u32);
    }
    if file_last_path_id != -1
        && file_path_id_valid(file_last_path_id)
        && _stricmp(ext, addr_of!(file_last_ext) as *const u8) == 0
        && file_last_path_id != path_root
        && find(file_last_path_id)
    {
        return open_found(f, mode as u32);
    }
    find(PATH_ANY);
    let r = open_found(f, mode as u32);
    if r == 0 {
        file_last_path_id = (*f).path_id;
        last_ext_copy(ext);
    }
    r
}
unsafe fn file_close(f: *mut File) -> i32 {
    let s = slot_p((*f).slot);
    if (*f).packentry.is_null() {
        vfile_w_ft_close((*f).slot);
    }
    let r;
    if !(*f).packentry.is_null() {
        r = 0;
        vfile_w_packfile_fclose((*f).packentry);
    } else {
        r = vfile_w_fclose((*s).fp);
    }
    (*s).fp = null_mut();
    (*f).packentry = null_mut();
    if r != 0 && (*s).error == 0 {
        (*s).error = FILE_ERR_IO;
    }
    (*s).mode = 0;
    let err = (*s).error;
    (*f).slot = -1;
    err
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_close(f: *mut File) -> i32 {
    count(F_CLOSE);
    file_close(f)
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_get_async_status(f: *mut File) -> i32 {
    count(F_GET_ASYNC_STATUS);
    if (*f).slot >= 0 {
        let s = slot_p((*f).slot);
        let o = (*s).owner;
        if !(*o).packentry.is_null() && ((*(*(*o).packentry).packfile).flags & 1) != 0 {
            return vfile_w_packfile_fstatus((*o).packentry);
        }
    }
    1
}
unsafe fn file_size(f: *mut File, name: *const u8, path_id: i32) -> i32 {
    if !name.is_null() && !file_find(f, name, path_id) {
        return FILE_ERR_NOT_FOUND;
    }
    if !(*f).packentry.is_null() {
        return (*(*f).packentry).size as i32;
    }
    if (*f).slot < 0 {
        let fp = vfile_w_fopen((*f).full_path.as_ptr(), b"rb\0".as_ptr());
        if fp.is_null() {
            return FILE_ERR_NOT_FOUND;
        }
        let n = vfile_w_filelength(vfile_w_fileno(fp));
        vfile_w_fclose(fp);
        return n;
    }
    (*slot_p((*f).slot)).size
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_size(f: *mut File, name: *const u8, path_id: i32) -> i32 {
    count(F_SIZE);
    file_size(f, name, path_id)
}
unsafe fn file_seek(f: *mut File, mut pos: i32, origin: i32) -> i32 {
    let s = slot_p((*f).slot);
    if origin == 1 {
        pos = pos.wrapping_add((*s).pos);
    } else if origin == 2 {
        pos = pos.wrapping_add(file_size(f, null(), PATH_ANY));
    }
    let target = pos;
    if check_flags(f, FILE_READ as i32) != 0
        && (*s).buf_start != -1
        && target >= (*s).buf_start
        && target < (*s).buf_start.wrapping_add((*s).buf_len)
    {
        (*s).pos = target;
        (*s).buf_pos = target.wrapping_sub((*s).buf_start);
        return 0;
    }
    let e = (*f).packentry;
    (*s).pos = target;
    (*s).buf_pos = 0;
    (*s).buf_len = 0;
    (*s).buf_start = -1;
    if !e.is_null() {
        if vfile_w_packfile_fseek(e, target, 0) == 0 {
            return FILE_ERR_IO;
        }
    } else if vfile_w_fseek((*s).fp, target, 0) != 0 {
        return FILE_ERR_IO;
    }
    0
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_seek(f: *mut File, pos: i32, origin: i32) -> i32 {
    count(F_SEEK);
    file_seek(f, pos, origin)
}
unsafe fn file_tell(f: *mut File) -> i32 {
    (*slot_p((*f).slot)).pos
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_tell(f: *mut File) -> i32 {
    count(F_TELL);
    file_tell(f)
}
unsafe fn file_eof(f: *mut File) -> bool {
    let s = slot_p((*f).slot);
    (*s).pos >= (*s).size
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_eof(f: *mut File) -> bool {
    count(F_EOF);
    file_eof(f)
}
unsafe fn file_error(f: *mut File) -> i32 {
    if (*f).slot < 0 {
        return 0;
    }
    (*slot_p((*f).slot)).error
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_error(f: *mut File) -> i32 {
    count(F_ERROR);
    file_error(f)
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_is_open(f: *mut File) -> bool {
    count(F_IS_OPEN);
    (*f).slot >= 0
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_Delete(f: *mut File, name: *const u8, path_id: i32) -> i32 {
    count(F_DELETE);
    if !name.is_null() && !disk_find(f, name, path_id) {
        return FILE_ERR_NOT_FOUND;
    }
    if !(*f).packentry.is_null() || crate::mods::game::is_in_mods((*f).full_path.as_ptr()) {
        return FILE_ERR_IN_PACK;
    }
    let r = vfile_w_unlink((*f).full_path.as_ptr());
    (*f).found = 0;
    if r != 0 {
        FILE_ERR_IO
    } else {
        0
    }
}
/// File::get_attributes (0x514bf0; round 15, retire_b): 2 read-only, 4 archive, 3 for a packfile entry. Called by the
/// script editor only; as rs_vfile_file_delete_small_files, public in a --retire vfile build only, and not counted.
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_get_attributes(f: *mut File, name: *const u8, path_id: i32) -> i32 {
    if !name.is_null() && !disk_find(f, name, path_id) {
        return FILE_ERR_NOT_FOUND;
    }
    if !(*f).packentry.is_null() || crate::mods::game::is_in_mods((*f).full_path.as_ptr()) {
        return 3;
    }
    let a = vfile_w_get_attributes((*f).full_path.as_ptr());
    if a == 0xffff_ffff {
        return FILE_ERR_IO;
    }
    let mut attributes = 0;
    if a & A_RDONLY != 0 {
        attributes = 2;
    }
    if a & A_ARCH != 0 {
        attributes |= 4;
    }
    attributes
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_make_backup(f: *mut File, new_name: *const u8, name: *const u8, path_id: i32) -> i32 {
    count(F_MAKE_BACKUP);
    let mut dir = [0u8; 0x110];
    // path is 256 bytes in the C++ (sprintf "%s\\%s" overflows it for a long name): larger here, counted.
    let mut path = [0u8; 0x110 + 0x400];
    if !name.is_null() && !disk_find(f, name, path_id) {
        return FILE_ERR_NOT_FOUND;
    }
    if !(*f).packentry.is_null() || crate::mods::game::is_in_mods((*f).full_path.as_ptr()) {
        return FILE_ERR_IN_PACK;
    }
    strcpy(dir.as_mut_ptr(), (*f).full_path.as_ptr());
    *strrchr(dir.as_ptr(), b'\\') = 0;
    if strlen(dir.as_ptr()) + 1 + strlen(new_name) >= 256 {
        count(EV_BACKUP_PATH_LONG);
    }
    strcpy(path.as_mut_ptr(), dir.as_ptr());
    strcat(path.as_mut_ptr(), b"\\\0".as_ptr());
    strcat(path.as_mut_ptr(), new_name);
    if vfile_w_rename((*f).full_path.as_ptr(), path.as_ptr()) != 0 {
        return FILE_ERR_IO;
    }
    strcpy((*f).full_path.as_mut_ptr(), path.as_ptr());
    0
}

// ==== File (unnamed_vfile_rw_0x525720.cpp) =============================================================================

#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_read_String_raw(f: *mut File, s: *mut VString) {
    count(F_READ_STRING_RAW);
    read_string_raw(f, s);
}
unsafe fn read_string_raw(f: *mut File, s: *mut VString) {
    vfile_string_free(s);
    (*s).max_len = 0;
    let len = file_read_uint16(f, 0, 0) as i32;
    if len != 0 {
        vfile_string_alloc(s, len);
        file_read(f, (*s).buf as *mut c_void, len, 0, 0);
        *(*s).buf.offset(len as isize) = 0;
    }
}
/// The scalar readers: the version check, one read, the default on an error.
#[inline]
unsafe fn read_scalar<T: Copy>(f: *mut File, min_ver: i32, def: T) -> T {
    if !check_version(f, min_ver) {
        return def;
    }
    let mut v = core::mem::MaybeUninit::<T>::zeroed();
    file_read(f, v.as_mut_ptr() as *mut c_void, core::mem::size_of::<T>() as i32, 0, 0);
    if file_error(f) != 0 {
        return def;
    }
    v.assume_init()
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_read_bool(f: *mut File, min_ver: i32, def: bool) -> bool {
    count(F_READ_BOOL);
    if !check_version(f, min_ver) {
        return def;
    }
    let mut v: u8 = 0;
    file_read(f, &mut v as *mut u8 as *mut c_void, 1, 0, 0);
    if file_error(f) != 0 {
        return def;
    }
    v != 0
}
unsafe fn file_read_int8(f: *mut File, min_ver: i32, def: i8) -> i8 {
    read_scalar::<i8>(f, min_ver, def)
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_read_int8(f: *mut File, min_ver: i32, def: i8) -> i8 {
    count(F_READ_INT8);
    file_read_int8(f, min_ver, def)
}
unsafe fn file_read_uint8(f: *mut File, min_ver: i32, def: u8) -> u8 {
    read_scalar::<u8>(f, min_ver, def)
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_read_uint8(f: *mut File, min_ver: i32, def: u8) -> u8 {
    count(F_READ_UINT8);
    file_read_uint8(f, min_ver, def)
}
unsafe fn file_read_int16(f: *mut File, min_ver: i32, def: i16) -> i16 {
    read_scalar::<i16>(f, min_ver, def)
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_read_int16(f: *mut File, min_ver: i32, def: i16) -> i16 {
    count(F_READ_INT16);
    file_read_int16(f, min_ver, def)
}
unsafe fn file_read_uint16(f: *mut File, min_ver: i32, def: u16) -> u16 {
    read_scalar::<u16>(f, min_ver, def)
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_read_uint16(f: *mut File, min_ver: i32, def: u16) -> u16 {
    count(F_READ_UINT16);
    file_read_uint16(f, min_ver, def)
}
unsafe fn file_read_int(f: *mut File, min_ver: i32, def: i32) -> i32 {
    read_scalar::<i32>(f, min_ver, def)
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_read_int(f: *mut File, min_ver: i32, def: i32) -> i32 {
    count(F_READ_INT);
    file_read_int(f, min_ver, def)
}
unsafe fn file_read_uint(f: *mut File, min_ver: i32, def: u32) -> u32 {
    read_scalar::<u32>(f, min_ver, def)
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_read_uint(f: *mut File, min_ver: i32, def: u32) -> u32 {
    count(F_READ_UINT);
    file_read_uint(f, min_ver, def)
}
unsafe fn file_read_float(f: *mut File, min_ver: i32, def: f32) -> f32 {
    // By bits (a float that is read is never computed on).
    f32::from_bits(read_scalar::<u32>(f, min_ver, def.to_bits()))
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_read_float(f: *mut File, min_ver: i32, def: f32) -> f32 {
    count(F_READ_FLOAT);
    file_read_float(f, min_ver, def)
}
unsafe fn file_read_vector(f: *mut File, v: *mut f32, min_ver: i32, def: *const f32) {
    if !check_version(f, min_ver) {
        core::ptr::copy(def, v, 3);
        return;
    }
    file_read(f, v as *mut c_void, 12, min_ver, 0);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_read_vector(f: *mut File, v: *mut f32, min_ver: i32, def: *const f32) {
    count(F_READ_VECTOR);
    file_read_vector(f, v, min_ver, def);
}
unsafe fn file_read_quaternion(f: *mut File, q: *mut f32, min_ver: i32, def: *const f32) {
    if !check_version(f, min_ver) {
        core::ptr::copy(def, q, 4);
        return;
    }
    for k in 0..4 {
        *q.add(k) = file_read_float(f, 0, 0.0);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_read_quaternion(f: *mut File, q: *mut f32, min_ver: i32, def: *const f32) {
    count(F_READ_QUATERNION);
    file_read_quaternion(f, q, min_ver, def);
}
/// matrix: rvec +0, uvec +12, fvec +24 (floats 0, 3, 6).
unsafe fn file_read_matrix(f: *mut File, m: *mut f32, min_ver: i32, def: *const f32) {
    if !check_version(f, min_ver) {
        // operator=: rvec, uvec, fvec.
        core::ptr::copy(def, m, 9);
        return;
    }
    let z = addr_of!(file_zero_vector) as *const f32;
    file_read_vector(f, m.add(6), 0, z);
    file_read_vector(f, m, 0, z);
    file_read_vector(f, m.add(3), 0, z);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_read_matrix(f: *mut File, m: *mut f32, min_ver: i32, def: *const f32) {
    count(F_READ_MATRIX);
    file_read_matrix(f, m, min_ver, def);
}
/// matrix43: m[4][3], m[r][c] = float r * 3 + c.
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_read_matrix43(f: *mut File, m: *mut f32, min_ver: i32, def: *const f32) {
    count(F_READ_MATRIX43);
    if !check_version(f, min_ver) {
        core::ptr::copy(def, m, 12);
        return;
    }
    const ORDER: [usize; 12] = [0, 3, 6, 1, 4, 7, 2, 5, 8, 9, 10, 11];
    for &k in ORDER.iter() {
        *m.add(k) = file_read_float(f, 0, 0.0);
    }
    // MODERN_BUILD: m[1][0], m[2][0], m[3][0] = 0 (the original's fourth-column stores, in bounds).
    *m.add(3) = 0.0;
    *m.add(6) = 0.0;
    *m.add(9) = 0.0;
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_read_String(f: *mut File, s: *mut VString, min_ver: i32, def: *const u8) {
    count(F_READ_STRING_OBJ);
    if !check_version(f, min_ver) {
        if !def.is_null() {
            vfile_string_assign(s, def);
        } else {
            vfile_string_assign(s, empty());
        }
        return;
    }
    read_string_raw(f, s);
}
unsafe fn file_read_string_buf(f: *mut File, buf: *mut u8, mut max: i32, min_ver: i32, def: *const u8) {
    if max == -1 {
        max = 0xffff;
    }
    if !check_version(f, min_ver) {
        if !def.is_null() {
            strncpy(buf, def, max as usize);
        }
        return;
    }
    let len = file_read_uint16(f, 0, 0) as i32;
    if len != 0 {
        if len < max {
            file_read(f, buf as *mut c_void, len, 0, 0);
            *buf.offset(len as isize) = 0;
            return;
        }
        file_read(f, buf as *mut c_void, max - 1, 0, 0);
        *buf.offset((max - 1) as isize) = 0;
        let mut skip = len - max + 1;
        while skip > 0 {
            file_read_int8(f, 0, 0);
            skip -= 1;
        }
        return;
    }
    *buf = 0;
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_read_string_buf(f: *mut File, buf: *mut u8, max: i32, min_ver: i32, def: *const u8) {
    count(F_READ_STRING_BUF);
    file_read_string_buf(f, buf, max, min_ver, def);
}
unsafe fn file_read_string(f: *mut File, buf: *mut u8, mut max: i32, min_ver: i32, def: *const u8) {
    if max == -1 {
        max = 0xffff;
    }
    if !check_version(f, min_ver) {
        if !def.is_null() {
            strcpy(buf, def);
        }
        return;
    }
    let mut i: i32 = 0;
    loop {
        let c = file_read_int8(f, 0, 0) as i32;
        if c == 0 {
            break;
        }
        if i < max {
            *buf.offset(i as isize) = c as u8;
            i += 1;
        }
    }
    *buf.offset(i as isize) = 0;
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_read_string(f: *mut File, buf: *mut u8, max: i32, min_ver: i32, def: *const u8) {
    count(F_READ_STRING);
    file_read_string(f, buf, max, min_ver, def);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_read_line(f: *mut File, buf: *mut u8, _size: i32, min_ver: i32) -> i32 {
    count(F_READ_LINE);
    *buf = 0;
    if !check_version(f, min_ver) {
        return 0;
    }
    let mut n: i32 = 0;
    let mut c = file_read_int8(f, 0, 0) as u8;
    while c != 0 && c != b'\r' && c != b'\n' {
        *buf.offset(n as isize) = c;
        c = file_read_int8(f, 0, 0) as u8;
        n += 1;
    }
    *buf.offset(n as isize) = 0;
    while c == b'\r' || c == b'\n' {
        c = file_read_int8(f, 0, 0) as u8;
    }
    if c != 0 {
        file_seek(f, -1, 1);
    }
    n
}

unsafe fn file_read(f: *mut File, buf: *mut c_void, mut len: i32, min_ver: i32, _unused: i32) -> i32 {
    let total = len;
    let s = slot_p((*f).slot);
    (*s).num_ops = (*s).num_ops.wrapping_add(1);
    if (*s).version < min_ver || (*s).error != 0 {
        return 0;
    }
    let avail = (*s).buf_len.wrapping_sub((*s).buf_pos);
    let mut n = imin(avail, len);
    let k = if n > 0 { n } else { 0 };
    core::ptr::copy(
        ((*s).buffer.as_ptr()).offset((*s).buf_pos as isize),
        buf as *mut u8,
        k as usize,
    );
    (*s).buf_pos = (*s).buf_pos.wrapping_add(n);
    let rem = len.wrapping_sub(n);
    if rem > 0 {
        let dst = (buf as *mut u8).offset(n as isize);
        let mut got: i32;
        if rem >= FILE_BUFFER_SIZE {
            (*s).buf_pos = 0;
            (*s).buf_len = 0;
            (*s).buf_start = -1;
            if !(*s).fp.is_null() {
                got = vfile_w_fread(dst as *mut c_void, 1, rem as usize, (*s).fp) as i32;
            } else {
                got = vfile_w_packfile_fread(dst as *mut c_void, 1, rem, (*f).packentry, 0);
            }
        } else {
            let pos = (*s).pos;
            let left = (*s).size.wrapping_sub(n).wrapping_sub(pos);
            len = imin(left, FILE_BUFFER_SIZE);
            let sb = (*s).buffer.as_mut_ptr();
            if !(*s).fp.is_null() {
                (*s).buf_len = vfile_w_fread(sb as *mut c_void, 1, len as isize as usize, (*s).fp) as i32;
                if (*s).buf_len < len && !file_eof(f) {
                    (*slot_p((*f).slot)).error = FILE_ERR_IO;
                }
                got = len;
            } else {
                got = vfile_w_packfile_fread(sb as *mut c_void, 1, len, (*f).packentry, 0);
            }
            (*s).buf_len = got;
            (*s).buf_start = n.wrapping_add((*s).pos);
            got = imin(left, rem);
            if got < 0 {
                got = 0;
            }
            core::ptr::copy((*s).buffer.as_ptr(), dst, got as usize);
            (*s).buf_pos = got;
        }
        n = n.wrapping_add(got);
    }
    if (*s).flags & 1 != 0 {
        vfile_cipher_crypt((*s).cipher.as_mut_ptr(), buf, n);
    }
    (*s).pos = (*s).pos.wrapping_add(n);
    (*s).num_bytes = (*s).num_bytes.wrapping_add(n);
    if total != n {
        (*s).error = FILE_ERR_SHORT;
    }
    n
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_read(f: *mut File, buf: *mut c_void, len: i32, min_ver: i32, unused: i32) -> i32 {
    count(F_READ);
    file_read(f, buf, len, min_ver, unused)
}

// The writers.
unsafe fn file_write(f: *mut File, buf: *const c_void, len: i32) {
    let s = slot_p((*f).slot);
    let mut key = [0u32; 3];
    (*s).num_ops = (*s).num_ops.wrapping_add(1);
    if (*s).error != 0 || len == 0 {
        return;
    }
    vfile_w_ft_write((*f).slot, buf, len);
    if (*s).flags & 1 != 0 {
        vfile_cipher_get_key((*s).cipher.as_mut_ptr(), key.as_mut_ptr());
        vfile_cipher_crypt((*s).cipher.as_mut_ptr(), buf as *mut c_void, len);
    }
    let n = vfile_w_fwrite(buf, len as isize as usize, 1, (*s).fp);
    if (*s).flags & 1 != 0 {
        vfile_cipher_set_key((*s).cipher.as_mut_ptr(), key.as_ptr());
        vfile_cipher_crypt((*s).cipher.as_mut_ptr(), buf as *mut c_void, len);
    }
    if n != 0 {
        (*s).pos = (*s).pos.wrapping_add(len);
        (*s).num_bytes = (*s).num_bytes.wrapping_add(len);
        return;
    }
    (*s).error = FILE_ERR_WRITE;
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_write(f: *mut File, buf: *const c_void, len: i32) {
    count(F_WRITE);
    file_write(f, buf, len);
}
#[inline]
unsafe fn write_val<T: Copy>(f: *mut File, v: T) {
    file_write(f, &v as *const T as *const c_void, core::mem::size_of::<T>() as i32);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_write_bool(f: *mut File, v: u8) {
    count(F_WRITE_BOOL);
    write_val::<u8>(f, (v == 1) as u8);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_write_int8(f: *mut File, v: i8) {
    count(F_WRITE_INT8);
    write_val(f, v);
}
unsafe fn file_write_uint8(f: *mut File, v: u8) {
    write_val(f, v);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_write_uint8(f: *mut File, v: u8) {
    count(F_WRITE_UINT8);
    file_write_uint8(f, v);
}
unsafe fn file_write_int16(f: *mut File, v: i16) {
    write_val(f, v);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_write_int16(f: *mut File, v: i16) {
    count(F_WRITE_INT16);
    file_write_int16(f, v);
}
unsafe fn file_write_uint16(f: *mut File, v: u16) {
    write_val(f, v);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_write_uint16(f: *mut File, v: u16) {
    count(F_WRITE_UINT16);
    file_write_uint16(f, v);
}
unsafe fn file_write_int(f: *mut File, v: i32) {
    write_val(f, v);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_write_int(f: *mut File, v: i32) {
    count(F_WRITE_INT);
    file_write_int(f, v);
}
unsafe fn file_write_uint(f: *mut File, v: u32) {
    write_val(f, v);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_write_uint(f: *mut File, v: u32) {
    count(F_WRITE_UINT);
    file_write_uint(f, v);
}
unsafe fn file_write_float(f: *mut File, v: f32) {
    write_val::<u32>(f, v.to_bits());
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_write_float(f: *mut File, v: f32) {
    count(F_WRITE_FLOAT);
    file_write_float(f, v);
}
unsafe fn file_write_vector(f: *mut File, v: *const f32) {
    file_write(f, v as *const c_void, 12);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_write_vector(f: *mut File, v: *const f32) {
    count(F_WRITE_VECTOR);
    file_write_vector(f, v);
}
unsafe fn file_write_quaternion(f: *mut File, q: *const f32) {
    for k in 0..4 {
        file_write_float(f, *q.add(k));
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_write_quaternion(f: *mut File, q: *const f32) {
    count(F_WRITE_QUATERNION);
    file_write_quaternion(f, q);
}
unsafe fn file_write_matrix(f: *mut File, m: *const f32) {
    file_write_vector(f, m.add(6));
    file_write_vector(f, m);
    file_write_vector(f, m.add(3));
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_write_matrix(f: *mut File, m: *const f32) {
    count(F_WRITE_MATRIX);
    file_write_matrix(f, m);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_write_matrix43(f: *mut File, m: *const f32) {
    count(F_WRITE_MATRIX43);
    const ORDER: [usize; 12] = [0, 3, 6, 1, 4, 7, 2, 5, 8, 9, 10, 11];
    for &k in ORDER.iter() {
        file_write_float(f, *m.add(k));
    }
}
unsafe fn file_write_string(f: *mut File, mut s: *const u8, mut len: i32) {
    if s.is_null() {
        s = empty();
    }
    if len < 0 {
        len = strlen(s) as i32;
    }
    file_write_uint16(f, len as u16);
    if len != 0 {
        file_write(f, s as *const c_void, len);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_write_string(f: *mut File, s: *const u8, len: i32) {
    count(F_WRITE_STRING);
    file_write_string(f, s, len);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_write_string_z(f: *mut File, mut s: *const u8) {
    count(F_WRITE_STRING_Z);
    if s.is_null() {
        s = empty();
    }
    file_write(f, s as *const c_void, (strlen(s) + 1) as i32);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_write_line(f: *mut File, mut text: *const u8, mut len: i32) {
    count(F_WRITE_LINE);
    let s = slot_p((*f).slot);
    if (*s).error != 0 {
        return;
    }
    if text.is_null() {
        text = empty();
    }
    if len < 0 {
        len = strlen(text) as i32;
    }
    if len == 0 || vfile_w_fwrite(text as *const c_void, len as isize as usize, 1, (*s).fp) != 0 {
        if vfile_w_fwrite(b"\n\0".as_ptr() as *const c_void, 1, 1, (*s).fp) != 0 {
            return;
        }
    }
    (*s).error = FILE_ERR_WRITE;
}

// The sync calls: read in read mode, else write.
#[inline]
unsafe fn reading(f: *mut File) -> bool {
    check_flags(f, FILE_READ as i32) != 0
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_sync_uint8(f: *mut File, v: *mut u8, min_ver: i32, def: u8) {
    count(F_SYNC_UINT8);
    if reading(f) {
        *v = file_read_uint8(f, min_ver, def);
    } else {
        file_write_uint8(f, *v);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_sync_int16(f: *mut File, v: *mut i16, min_ver: i32, def: i16) {
    count(F_SYNC_INT16);
    if reading(f) {
        *v = file_read_int16(f, min_ver, def);
    } else {
        file_write_int16(f, *v);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_sync_uint16(f: *mut File, v: *mut u16, min_ver: i32, def: u16) {
    count(F_SYNC_UINT16);
    if reading(f) {
        *v = file_read_uint16(f, min_ver, def);
    } else {
        file_write_uint16(f, *v);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_sync_int(f: *mut File, v: *mut i32, min_ver: i32, def: i32) {
    count(F_SYNC_INT);
    if reading(f) {
        *v = file_read_int(f, min_ver, def);
    } else {
        file_write_int(f, *v);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_sync_uint(f: *mut File, v: *mut u32, min_ver: i32, def: u32) {
    count(F_SYNC_UINT);
    if reading(f) {
        *v = file_read_uint(f, min_ver, def);
    } else {
        file_write_uint(f, *v);
    }
}
unsafe fn file_sync_float(f: *mut File, v: *mut f32, min_ver: i32, def: f32) {
    if reading(f) {
        *v = file_read_float(f, min_ver, def);
    } else {
        file_write_float(f, *v);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_sync_float(f: *mut File, v: *mut f32, min_ver: i32, def: f32) {
    count(F_SYNC_FLOAT);
    file_sync_float(f, v, min_ver, def);
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_sync_vector(f: *mut File, v: *mut f32, min_ver: i32, def: *const f32) {
    count(F_SYNC_VECTOR);
    if reading(f) {
        file_read_vector(f, v, min_ver, def);
    } else {
        file_write_vector(f, v);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_sync_quaternion(f: *mut File, q: *mut f32, min_ver: i32, def: *const f32) {
    count(F_SYNC_QUATERNION);
    if reading(f) {
        file_read_quaternion(f, q, min_ver, def);
    } else {
        file_write_quaternion(f, q);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_sync_matrix(f: *mut File, m: *mut f32, min_ver: i32, def: *const f32) {
    count(F_SYNC_MATRIX);
    if reading(f) {
        file_read_matrix(f, m, min_ver, def);
    } else {
        file_write_matrix(f, m);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_sync_string_buf(f: *mut File, buf: *mut u8, size: i32, min_ver: i32, def: *const u8) {
    count(F_SYNC_STRING_BUF);
    if reading(f) {
        file_read_string_buf(f, buf, size, min_ver, def);
    } else {
        file_write_string(f, buf, -1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_File_sync_bytes(f: *mut File, buf: *mut c_void, len: i32, min_ver: i32) {
    count(F_SYNC_BYTES);
    if reading(f) {
        file_read(f, buf, len, min_ver, 0);
    } else {
        file_write(f, buf, len);
    }
}

// ==== unnamed_vfile_array_0x544e50.cpp =================================================================================

unsafe fn read_vector_array(f: *mut File, v: *mut f32, count_: i32, min_ver: i32, def: *const f32) -> i32 {
    for i in 0..count_.max(0) {
        file_read_vector(f, v.offset(3 * i as isize), min_ver, def);
        let err = file_error(f);
        if err != 0 {
            return err;
        }
    }
    0
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_file_read_vector_array(f: *mut File, v: *mut f32, n: i32, min_ver: i32, def: *const f32) -> i32 {
    count(F_READ_VECTOR_ARRAY);
    read_vector_array(f, v, n, min_ver, def)
}
unsafe fn write_vector_array(f: *mut File, v: *const f32, n: i32) -> i32 {
    for i in 0..n.max(0) {
        file_write_vector(f, v.offset(3 * i as isize));
        let err = file_error(f);
        if err != 0 {
            return err;
        }
    }
    0
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_file_write_vector_array(f: *mut File, v: *const f32, n: i32) -> i32 {
    count(F_WRITE_VECTOR_ARRAY);
    write_vector_array(f, v, n)
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_file_sync_vector_array(f: *mut File, v: *mut f32, n: i32, min_ver: i32, def: *const f32) {
    count(F_SYNC_VECTOR_ARRAY);
    if check_flags(f, 1) != 0 {
        read_vector_array(f, v, n, min_ver, def);
    } else {
        write_vector_array(f, v, n);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_file_sync_float_pair_array(f: *mut File, v: *mut f32, n: i32, min_ver: i32, def: *const f32) {
    count(F_SYNC_FLOAT_PAIR_ARRAY);
    for i in 0..n.max(0) {
        file_sync_float(f, v.offset(2 * i as isize), min_ver, *def);
        file_sync_float(f, v.offset(2 * i as isize + 1), min_ver, *def.add(1));
    }
}
unsafe fn read_int16_array(f: *mut File, v: *mut i16, n: i32) -> i32 {
    for i in 0..n.max(0) {
        *v.offset(i as isize) = file_read_int16(f, 0, 0);
        let err = file_error(f);
        if err != 0 {
            return err;
        }
    }
    0
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_file_read_int16_array(f: *mut File, v: *mut i16, n: i32) -> i32 {
    count(F_READ_INT16_ARRAY);
    read_int16_array(f, v, n)
}
unsafe fn write_int16_array(f: *mut File, v: *const i16, n: i32) -> i32 {
    for i in 0..n.max(0) {
        file_write_int16(f, *v.offset(i as isize));
        let err = file_error(f);
        if err != 0 {
            return err;
        }
    }
    0
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_file_write_int16_array(f: *mut File, v: *const i16, n: i32) -> i32 {
    count(F_WRITE_INT16_ARRAY);
    write_int16_array(f, v, n)
}
#[no_mangle]
pub unsafe extern "C" fn rs_vfile_file_sync_int16_array(f: *mut File, v: *mut i16, n: i32) {
    count(F_SYNC_INT16_ARRAY);
    if check_flags(f, 1) != 0 {
        read_int16_array(f, v, n);
    } else {
        write_int16_array(f, v, n);
    }
}
