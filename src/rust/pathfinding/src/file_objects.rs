//! Round 12 of the parallel Rust port (2026-12-20, step 0, helper_a): the module `file_objects`, the objects that live
//! in a frame: the constructors and destructors of TextFile, File, FileReader, LineFile, StringPool, TextBuffer and the
//! two timers, `TextFile::Open` and `TextFile::Checksum`, and the variadic `TextBuffer_printf` (device 3).
//! Notes: src/rust/notes/file_objects.md; the devices: src/rust/notes/devices.md. Glue: modern/rust_file_objects.cpp,
//! header engine/rust/file_objects_rust.h (the x64 layout asserts the mirrors below rely on).
//!
//! The data stays C++'s. Calls into other units go through the glue's `file_objects_cb_*` shims (their public C++
//! names, so whatever module owns them, C++ or Rust, answers). A constructor writes the fields in the C++'s store order.

// The whole module is the game side (the glue's shims and the C++ data): not built by cargo test, which links none of them.
#![cfg(not(test))]

use core::ffi::{c_char, c_int, c_uint, c_void};
use core::ptr::{addr_of_mut, null_mut};

// ---- Counter slots (the order of file_objects_rust.h's FO_* enum) -------------------------------------------------
pub const C_TEXTFILE_CTOR: usize = 0;
pub const C_TEXTFILE_DTOR: usize = 1;
pub const C_TEXTFILE_OPEN: usize = 2;
pub const C_TEXTFILE_CHECKSUM: usize = 3;
pub const C_STRINGPOOL_CTOR: usize = 4;
pub const C_STRINGPOOL_CTOR_BUF: usize = 5;
pub const C_STRINGPOOL_CTOR_SIZE: usize = 6;
pub const C_STRINGPOOL_DTOR: usize = 7;
pub const C_GAMETIMER_CTOR: usize = 8;
pub const C_REALTIMETIMER_CTOR: usize = 9;
pub const C_LINEFILE_DTOR: usize = 10;
pub const C_LINEFILE_CTOR: usize = 11;
pub const C_TEXTBUFFER_CTOR: usize = 12;
pub const C_TEXTBUFFER_DTOR: usize = 13;
pub const C_FILE_CTOR: usize = 14;
pub const C_FILEREADER_CTOR: usize = 15;
pub const C_FILE_DTOR: usize = 16;
pub const C_TEXTBUFFER_PRINTF: usize = 17;
pub const C_COUNT: usize = 18;

rs_counters!(safe rs_file_objects_counters, FileObjectsCounters, C_COUNT);

// ---- Mirrors (x64; sizes and offsets asserted in file_objects_rust.h) -----------------------------------------------
#[repr(C)]
pub struct TextFile {
    pub buffer: *mut c_char,     // +0x00
    pub cursor: *mut c_char,     // +0x08
    pub filename: [c_char; 0x40], // +0x10
    pub line: c_int,             // +0x50
    pub size: c_int,             // +0x54
}
#[repr(C)]
pub struct File {
    pub _r0: c_int,              // +0x00 (path id; not written by the constructor)
    pub found: bool,             // +0x04
    pub full_path: [c_char; 0x103], // +0x05
    pub packentry: *mut c_void,  // +0x108
    pub _r1: c_int,              // +0x110
    pub slot: c_int,             // +0x114
}
#[repr(C)]
pub struct FileReader {
    pub mode: c_int,             // +0x00
    pub file: *mut File,         // +0x08
    pub buffer: *mut u8,         // +0x10
    pub pos: c_int,              // +0x18
    pub size: c_int,             // +0x1c
}
#[repr(C)]
pub struct LineFile {
    pub fp: *mut c_void,         // +0x00
    pub buffer: *mut c_char,     // +0x08
    pub end: *mut c_char,        // +0x10
    pub cur: *mut c_char,        // +0x18
    pub count: c_int,            // +0x20
    pub buffer_size: c_int,      // +0x24
    pub flags: c_int,            // +0x28
}
#[repr(C)]
pub struct StringPool {
    pub pool: *mut c_char,       // +0x00
    pub allocated: bool,         // +0x08
    pub max_length: c_int,       // +0x0c
    pub length: c_int,           // +0x10
    pub count: c_int,            // +0x14
}
#[repr(C)]
pub struct TextBuffer {
    pub buf: *mut c_char,        // +0x00
    pub external: bool,          // +0x08
    pub size: c_int,             // +0x0c
    pub length: c_int,           // +0x10
    pub max_lines: c_int,        // +0x14
    pub num_lines: c_int,        // +0x18
}
#[repr(C)]
pub struct Timer {
    pub value: c_int,
}
const _: () = assert!(core::mem::size_of::<TextFile>() == 0x58);
const _: () = assert!(core::mem::size_of::<File>() == 0x118);
const _: () = assert!(core::mem::offset_of!(File, packentry) == 0x108 && core::mem::offset_of!(File, slot) == 0x114);
const _: () = assert!(core::mem::size_of::<FileReader>() == 0x20);
const _: () = assert!(core::mem::size_of::<LineFile>() == 0x30 && core::mem::offset_of!(LineFile, flags) == 0x28);
const _: () = assert!(core::mem::size_of::<StringPool>() == 0x18);
const _: () = assert!(core::mem::size_of::<TextBuffer>() == 0x20 && core::mem::offset_of!(TextBuffer, num_lines) == 0x18);

const PATH_ANY: c_int = 9999999;

extern "C" {
    // The C++ world, through the glue (modern/rust_file_objects.cpp).
    #[link_name = "rs_files_packfile_find_in_packfile"] fn file_objects_cb_packfile_find_in_packfile(vpp: *const c_char, name: *const c_char, size: *mut c_int, offset: *mut c_int) -> c_int;
    #[link_name = "rs_allocators_allocate_in_commonblock"] fn file_objects_cb_allocate_in_commonblock(size: c_int) -> *mut c_void;
    #[link_name = "rs_allocators_deallocate_from_commonblock"] fn file_objects_cb_deallocate_from_commonblock(p: *mut c_void);
    #[link_name = "rs_tb_ft_table_open"] fn file_objects_cb_table_open(name: *const c_char, buf: *const c_char, size: c_int);
    #[link_name = "rs_files_crc_init"] fn file_objects_cb_crc_init(c: *mut c_uint);
    #[link_name = "rs_files_crc_update"] fn file_objects_cb_crc_update(c: *mut c_uint, buf: *const c_void, len: c_int) -> c_uint;
    #[link_name = "rs_files_sp_init"] fn file_objects_cb_StringPool_Init(p: *mut StringPool, pool: *mut c_char, max_length: c_int, allocated: bool);
    #[link_name = "rs_parse_strings_TextBuffer_clear"] fn file_objects_cb_TextBuffer_clear(t: *mut TextBuffer);
    #[link_name = "rs_parse_strings_TextBuffer_append"] fn file_objects_cb_TextBuffer_append(t: *mut TextBuffer, s: *const c_char);
    #[link_name = "rs_allocators_delete"] fn file_objects_cb_delete(p: *mut c_void);
    #[link_name = "fclose"] fn file_objects_cb_fclose(fp: *mut c_void) -> c_int;
    fn file_objects_textbuffer_min_size_ptr() -> *mut c_int;
    fn file_objects_textbuffer_overrun_text_ptr() -> *const c_char;
    // parse.cpp's data (plain C++ globals: not mangled).
    static mut file_blast_buffer: *mut c_char;
    static mut file_blast_filename: [c_char; 0x30];
    fn strcpy(d: *mut c_char, s: *const c_char) -> *mut c_char;
    fn strlen(s: *const c_char) -> usize;
}
#[inline(always)] #[allow(non_snake_case)]
unsafe fn file_objects_cb_TextFile_Close(t: *mut TextFile) { crate::parse_strings::rs_parse_strings_Close(t.cast()) }
#[inline(always)] #[allow(non_snake_case)]
unsafe fn file_objects_cb_TextFile_Rewind(t: *mut TextFile) { crate::parse_strings::rs_parse_strings_Rewind(t.cast()) }
#[inline(always)] #[allow(non_snake_case)]
unsafe fn file_objects_cb_File_open(f: *mut File, name: *const c_char, mode: c_int, path_id: c_int) -> c_int { crate::vfile::rs_vfile_File_open(f.cast(), name.cast(), mode, path_id) }
#[inline(always)] #[allow(non_snake_case)]
unsafe fn file_objects_cb_File_size(f: *mut File, name: *const c_char, path_id: c_int) -> c_int { crate::vfile::rs_vfile_File_size(f.cast(), name.cast(), path_id) }
#[inline(always)] #[allow(non_snake_case)]
unsafe fn file_objects_cb_File_read(f: *mut File, buf: *mut c_void, len: c_int, min_ver: c_int, unused: c_int) -> c_int { crate::vfile::rs_vfile_File_read(f.cast(), buf, len, min_ver, unused) }
#[inline(always)] #[allow(non_snake_case)]
unsafe fn file_objects_cb_File_close(f: *mut File) -> c_int { crate::vfile::rs_vfile_File_close(f.cast()) }
#[inline(always)] #[allow(non_snake_case)]
unsafe fn file_objects_cb_StringPool_Allocate(p: *mut StringPool, max_length: c_int) { crate::files::rs_files_sp_allocate(p.cast(), max_length) }
#[inline(always)] #[allow(non_snake_case)]
unsafe fn file_objects_cb_StringPool_Release(p: *mut StringPool) { crate::files::rs_files_sp_release(p.cast()) }
#[inline(always)]
unsafe fn file_objects_cb_new_array(size: usize) -> *mut c_char { crate::repro_host::operator_new_array(size).cast() }

// ---- TextFile (vsdk/parse.cpp) --------------------------------------------------------------------------------------
/// 0x515960 TextFile::TextFile
#[no_mangle]
pub unsafe extern "C" fn rs_file_objects_TextFile_ctor(t: *mut TextFile) {
    count(C_TEXTFILE_CTOR);
    (*t).buffer = null_mut();
    (*t).cursor = null_mut();
    (*t).filename[0] = 0;
}

/// 0x5159d0 TextFile::~TextFile (jmp Close)
#[no_mangle]
pub unsafe extern "C" fn rs_file_objects_TextFile_dtor(t: *mut TextFile) {
    count(C_TEXTFILE_DTOR);
    file_objects_cb_TextFile_Close(t);
}

/// 0x515d20 TextFile::Open. The local File is built and destroyed here in Rust, on every return path (device 1).
#[no_mangle]
pub unsafe extern "C" fn rs_file_objects_TextFile_Open(t: *mut TextFile, name: *const c_char, path_id: c_int) -> c_int {
    count(C_TEXTFILE_OPEN);
    let mut store = core::mem::MaybeUninit::<File>::uninit();
    let f = store.as_mut_ptr();
    rs_file_objects_File_ctor(f);

    // The C++ overruns filename for a longer name (round 20: a mod's table can name any file): such a file is not there.
    if strlen(name) >= (*t).filename.len() {
        (*t).filename[0] = 0;
        (*t).buffer = null_mut();
        rs_file_objects_File_dtor(f);
        return -4;
    }
    strcpy((*t).filename.as_mut_ptr(), name);
    (*t).buffer = null_mut();
    if !file_blast_buffer.is_null() {
        let mut offset: c_int = 0;
        if file_objects_cb_packfile_find_in_packfile(addr_of_mut!(file_blast_filename) as *const c_char,
            (*t).filename.as_ptr(), addr_of_mut!((*t).size), &mut offset) == 0 {
            rs_file_objects_File_dtor(f);
            return 1;
        }
        (*t).buffer = file_blast_buffer.offset(offset as isize);
    }

    if (*t).buffer.is_null() {
        let rval = file_objects_cb_File_open(f, name, 1, path_id);
        if rval < 0 {
            rs_file_objects_File_dtor(f);
            return rval;
        }
        (*t).size = file_objects_cb_File_size(f, core::ptr::null(), PATH_ANY);
        (*t).buffer = file_objects_cb_allocate_in_commonblock((*t).size.wrapping_add(1)) as *mut c_char;
        *(*t).buffer.offset((*t).size as isize) = 0;
        file_objects_cb_File_read(f, (*t).buffer as *mut c_void, (*t).size, 0, 0);
        file_objects_cb_File_close(f);
    }

    file_objects_cb_table_open((*t).filename.as_ptr(), (*t).buffer, (*t).size);
    file_objects_cb_TextFile_Rewind(t);
    rs_file_objects_File_dtor(f);
    0
}

/// 0x516c70 TextFile::Checksum (a Crc32 on the stack: its inline constructor sets 0, then init, then update)
#[no_mangle]
pub unsafe extern "C" fn rs_file_objects_TextFile_Checksum(t: *mut TextFile) -> c_uint {
    count(C_TEXTFILE_CHECKSUM);
    let mut crc: c_uint = 0;
    file_objects_cb_crc_init(&mut crc);
    file_objects_cb_crc_update(&mut crc, (*t).buffer as *const c_void, (*t).size)
}

// ---- StringPool (vsdk/stringpool.cpp) -------------------------------------------------------------------------------
/// 0x544dc0 StringPool::StringPool()
#[no_mangle]
pub unsafe extern "C" fn rs_file_objects_StringPool_ctor(p: *mut StringPool) {
    count(C_STRINGPOOL_CTOR);
    (*p).allocated = false;
    (*p).length = 0;
    (*p).max_length = 0;
    (*p).pool = null_mut();
    (*p).count = 0;
}

/// 0x544de0 StringPool::StringPool(char *, int, bool)
#[no_mangle]
pub unsafe extern "C" fn rs_file_objects_StringPool_ctor_buf(p: *mut StringPool, pool: *mut c_char, max_length: c_int, allocated: bool) {
    count(C_STRINGPOOL_CTOR_BUF);
    file_objects_cb_StringPool_Init(p, pool, max_length, allocated);
}

/// 0x544e00 StringPool::StringPool(int)
#[no_mangle]
pub unsafe extern "C" fn rs_file_objects_StringPool_ctor_size(p: *mut StringPool, max_length: c_int) {
    count(C_STRINGPOOL_CTOR_SIZE);
    file_objects_cb_StringPool_Allocate(p, max_length);
}

/// 0x544e20 StringPool::~StringPool (jmp Release)
#[no_mangle]
pub unsafe extern "C" fn rs_file_objects_StringPool_dtor(p: *mut StringPool) {
    count(C_STRINGPOOL_DTOR);
    file_objects_cb_StringPool_Release(p);
}

// ---- The timers (vsdk/timestamp.cpp) --------------------------------------------------------------------------------
/// 0x501860 GameTimer::GameTimer
#[no_mangle]
pub unsafe extern "C" fn rs_file_objects_GameTimer_ctor(t: *mut Timer) {
    count(C_GAMETIMER_CTOR);
    (*t).value = -1;
}

/// 0x5019e0 RealtimeTimer::RealtimeTimer
#[no_mangle]
pub unsafe extern "C" fn rs_file_objects_RealtimeTimer_ctor(t: *mut Timer) {
    count(C_REALTIMETIMER_CTOR);
    (*t).value = -1;
}

// ---- LineFile (vsdk/unnamed_linefile_0x558340.cpp) ------------------------------------------------------------------
/// 0x558580 LineFile::LineFile. `flags` = 0 is round 7's settle site (RUST_FILES || SETTLE_UNINIT; files.md): every
/// Rust build has it, so the Rust always writes it.
#[no_mangle]
pub unsafe extern "C" fn rs_file_objects_LineFile_ctor(l: *mut LineFile) {
    count(C_LINEFILE_CTOR);
    (*l).fp = null_mut();
    (*l).buffer = null_mut();
    (*l).flags = 0;
}

/// 0x558590 LineFile::~LineFile
#[no_mangle]
pub unsafe extern "C" fn rs_file_objects_LineFile_dtor(l: *mut LineFile) {
    count(C_LINEFILE_DTOR);
    if !(*l).fp.is_null() {
        file_objects_cb_fclose((*l).fp);
    }
    if !(*l).buffer.is_null() {
        file_objects_cb_deallocate_from_commonblock((*l).buffer as *mut c_void);
    }
}

// ---- TextBuffer (vsdk/unnamed_string_0x5566e0.cpp) ------------------------------------------------------------------
/// 0x558110 TextBuffer::TextBuffer(char *, int, int)
#[no_mangle]
pub unsafe extern "C" fn rs_file_objects_TextBuffer_ctor(t: *mut TextBuffer, b: *mut c_char, mut sz: c_int, lines: c_int) {
    count(C_TEXTBUFFER_CTOR);
    let ms = file_objects_textbuffer_min_size_ptr();
    let mut min_size = *ms;
    if min_size < 1 {
        min_size = (strlen(file_objects_textbuffer_overrun_text_ptr()) as c_int).wrapping_add(2);
        *ms = min_size;
    }
    if !b.is_null() {
        (*t).external = true;
        (*t).buf = b;
    } else {
        (*t).external = false;
        if sz < min_size {
            sz = min_size;
        }
        (*t).buf = file_objects_cb_new_array(sz as isize as usize);
    }
    (*t).size = sz;
    (*t).max_lines = lines;
    file_objects_cb_TextBuffer_clear(t);
}

/// 0x558180 TextBuffer::~TextBuffer
#[no_mangle]
pub unsafe extern "C" fn rs_file_objects_TextBuffer_dtor(t: *mut TextBuffer) {
    count(C_TEXTBUFFER_DTOR);
    if !(*t).buf.is_null() && !(*t).external {
        file_objects_cb_delete((*t).buf as *mut c_void);
    }
}

/// 0x558300 TextBuffer_printf (device 3: a Rust variadic; the public C++ name jumps here). 1024-byte buffer as the
/// C++'s: a longer text overruns it on both sides.
#[no_mangle]
pub unsafe extern "C" fn rs_file_objects_TextBuffer_printf(tb: *mut TextBuffer, fmt: *const c_char, args: ...) {
    count(C_TEXTBUFFER_PRINTF);
    let mut tmp = [0 as c_char; 1024];
    crate::glue::cfmt::vsprintf(tmp.as_mut_ptr(), fmt, args);
    file_objects_cb_TextBuffer_append(tb, tmp.as_ptr());
}

// ---- File and FileReader (vsdk/unnamed_vfile_0x5128b0.cpp) ----------------------------------------------------------
/// 0x5140d0 File::File (store order full_path[0], packentry, slot, found)
#[no_mangle]
pub unsafe extern "C" fn rs_file_objects_File_ctor(f: *mut File) {
    count(C_FILE_CTOR);
    (*f).full_path[0] = 0;
    (*f).packentry = null_mut();
    (*f).slot = -1;
    (*f).found = false;
}

/// 0x5140f0 File::~File (closes an open file)
#[no_mangle]
pub unsafe extern "C" fn rs_file_objects_File_dtor(f: *mut File) {
    count(C_FILE_DTOR);
    if (*f).slot >= 0 {
        file_objects_cb_File_close(f);
    }
}

/// 0x513a20 FileReader::FileReader
#[no_mangle]
pub unsafe extern "C" fn rs_file_objects_FileReader_ctor(r: *mut FileReader) {
    count(C_FILEREADER_CTOR);
    (*r).mode = -1;
    (*r).buffer = null_mut();
}
