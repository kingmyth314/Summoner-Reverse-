//! The callbacks of modern/rust_skeleton.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_skeleton`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.
use core::ffi::c_char;
use crate::glue::cfmt::{fprintf, printf, sprintf};

/// `const char *skeleton_cb_add_unique(const char *s) { return ca_string_pool.AddUnique(s); }`: argument 1 = &ca_string_pool; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn skeleton_cb_add_unique(a0: *mut u8) -> *mut u8 {
    extern "C" { static mut ca_string_pool: u8;  }
    #[inline(always)]
    unsafe fn rs_files_sp_add_unique(a0: *mut u8, a1: *mut u8) -> *mut u8 { crate::files::rs_files_sp_add_unique(a0.cast(), a1.cast_const()).cast_mut() }
    rs_files_sp_add_unique(&raw mut ca_string_pool, a0)
}

/// `void skeleton_cb_pool_allocate(int n) { ca_string_pool.Allocate(n); }`: argument 1 = &ca_string_pool; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn skeleton_cb_pool_allocate(a0: i32) {
    extern "C" { static mut ca_string_pool: u8;  }
    #[inline(always)]
    unsafe fn rs_files_sp_allocate(a0: *mut u8, a1: i32) { crate::files::rs_files_sp_allocate(a0.cast(), a1) }
    rs_files_sp_allocate(&raw mut ca_string_pool, a0)
}

/// `void skeleton_cb_pool_release() { ca_string_pool.Release(); }`: argument 1 = &ca_string_pool.
#[no_mangle]
pub unsafe extern "C" fn skeleton_cb_pool_release() {
    extern "C" { static mut ca_string_pool: u8;  }
    #[inline(always)]
    unsafe fn rs_files_sp_release(a0: *mut u8) { crate::files::rs_files_sp_release(a0.cast()) }
    rs_files_sp_release(&raw mut ca_string_pool)
}

/// `void skeleton_cb_progress() { progress_update(0); }`: argument 1 = 0.
#[no_mangle]
pub unsafe extern "C" fn skeleton_cb_progress() {
    extern "C" { fn rs_ui_gadget_progress_update(a0: i32) -> bool; }
    rs_ui_gadget_progress_update(0);
}

// ---- Round 15 stage 2 (2026-12-23): the callbacks that do something themselves. With them modern/rust_skeleton.cpp is empty under
// `retired_skeleton`. The comment over each is its C++ line; written by hand and read twice against it, but for the plain field reads.

/// `int skeleton_cb_charinfo_flags(int index) { return char_infos[index].flags; }`
#[no_mangle]
pub unsafe extern "C" fn skeleton_cb_charinfo_flags(a0: i32) -> i32 {
    extern "C" { static mut char_infos: u8; }
    ((((&raw const char_infos as i64) + (((a0 as u32 as i64) as i32 as i64) * 0x488) + 0x300) as *const u32).read() as i64) as i32
}

/// `void skeleton_cb_delete_bytes(ubyte *p) { delete p; }`
#[no_mangle]
pub unsafe extern "C" fn skeleton_cb_delete_bytes(p: *mut u8) { delete(p) }

/// `void skeleton_cb_delete_skeleton(skeleton *s) { delete s; }`
#[no_mangle]
pub unsafe extern "C" fn skeleton_cb_delete_skeleton(s: *mut u8) {
    extern "C" { fn rs_object_life_skeleton_dtor(p: *mut u8); }
    if !s.is_null() {
        rs_object_life_skeleton_dtor(s);
        delete(s)
    }
}

/// `void skeleton_cb_delete_vim(vim *p) { delete p; }`
/// vim has no destructor.
#[no_mangle]
pub unsafe extern "C" fn skeleton_cb_delete_vim(p: *mut u8) { delete(p) }

/// `void skeleton_cb_error_no_character_room(const char *name) { sprintf(string_buffer, "Error loading character %s. No more base character room.\n" "Please up the MAX_BASE_CHARACTERS constant.", name); VSDK_ERROR(CHARACTER_CPP_PATH, 470, string_buffer); }`
#[no_mangle]
pub unsafe extern "C" fn skeleton_cb_error_no_character_room(name: *const c_char) -> ! {
    extern "C" { static mut string_buffer: c_char; }
    sprintf!(&raw mut string_buffer, c"Error loading character %s.  No more base character room.\nPlease up the MAX_BASE_CHARACTERS constant.".as_ptr(), name);
    error(c"D:\\projects\\Summoner\\pccode\\vsdk\\ca\\character.cpp".as_ptr(), 470, &raw const string_buffer)
}

/// `void skeleton_cb_error_cannot_load(const char *name) { sprintf(string_buffer, "Couldn't load character %s in charanim.tbl file.", name); VSDK_ERROR(CHARACTER_CPP_PATH, 1278, string_buffer); }`
/// Missing until 2026-12-25 (tools/extern-check.mjs); the exe still linked because character_create_base never returns null and the optimiser dropped the call.
#[no_mangle]
pub unsafe extern "C" fn skeleton_cb_error_cannot_load(name: *const c_char) -> ! {
    extern "C" { static mut string_buffer: c_char; }
    sprintf!(&raw mut string_buffer, c"Couldn't load character %s in charanim.tbl file.".as_ptr(), name);
    error(c"D:\\projects\\Summoner\\pccode\\vsdk\\ca\\character.cpp".as_ptr(), 1278, &raw const string_buffer)
}

/// `void skeleton_cb_error_skeleton_memory() { VSDK_ERROR(SKELETON_CPP_PATH, 692, "Skeletons using too much memory"); }`
#[no_mangle]
pub unsafe extern "C" fn skeleton_cb_error_skeleton_memory() -> ! {
    error(c"D:\\projects\\Summoner\\pccode\\vsdk\\ca\\skeleton.cpp".as_ptr(), 692, c"Skeletons using too much memory".as_ptr())
}

/// `int skeleton_cb_is_mempool_active() { return is_mempool_active(); }`
#[no_mangle]
pub unsafe extern "C" fn skeleton_cb_is_mempool_active() -> i32 {
    extern "C" { fn rs_allocators_is_mempool_active() -> bool; }
    rs_allocators_is_mempool_active() as i32
}

/// `void skeleton_cb_mem_indent() { mem_report_indent(); }`
#[no_mangle]
pub unsafe extern "C" fn skeleton_cb_mem_indent() { mem_report_indent() }

/// `void skeleton_cb_mem_line_empty(const char *label) { mem_report_line(label, ""); }`
#[no_mangle]
pub unsafe extern "C" fn skeleton_cb_mem_line_empty(label: *const c_char) { mem_report_line(label, c"".as_ptr()) }

/// `void skeleton_cb_mem_line_int(const char *label, int v) { mem_report_line(label, "%d", v); }`
#[no_mangle]
pub unsafe extern "C" fn skeleton_cb_mem_line_int(label: *const c_char, v: i32) {
    let mut t = [0 as c_char; 16];
    sprintf!(t.as_mut_ptr(), c"%d".as_ptr(), v);
    mem_report_line(label, t.as_ptr())
}

/// `void skeleton_cb_mem_unindent() { mem_report_unindent(); }`
#[no_mangle]
pub unsafe extern "C" fn skeleton_cb_mem_unindent() { mem_report_unindent() }

/// `void skeleton_cb_mempool_reset(Mempool *p) { p->ResetOffset(); }`
/// Mempool::ResetOffset is `offset = 0` (+0x0c).
#[no_mangle]
pub unsafe extern "C" fn skeleton_cb_mempool_reset(p: *mut u8) { (p.add(0xc) as *mut i32).write(0) }

/// `ubyte *skeleton_cb_new_bytes(int n) { return new ubyte[n]; }`
#[no_mangle]
pub unsafe extern "C" fn skeleton_cb_new_bytes(n: i32) -> *mut u8 { new_array(n, 1) }

/// `int *skeleton_cb_new_ints(int n) { return new int[n]; }`
#[no_mangle]
pub unsafe extern "C" fn skeleton_cb_new_ints(n: i32) -> *mut u8 { new_array(n, 4) }

/// `skeleton_morph *skeleton_cb_new_morphs(int n) { return new skeleton_morph[n]; }`
#[no_mangle]
pub unsafe extern "C" fn skeleton_cb_new_morphs(n: i32) -> *mut u8 { new_array(n, 0xc) }

/// `anim_pos_key *skeleton_cb_new_pos_keys(int n) { return new anim_pos_key[n]; }`
/// anim_pos_key() { time = 0; pos = the origin }: the C++ copies the origin from identity_matrix43's position (+0x24). 0x28 bytes, pos at +4.
#[no_mangle]
pub unsafe extern "C" fn skeleton_cb_new_pos_keys(n: i32) -> *mut u8 {
    extern "C" { static mut identity_matrix43: u8; }
    let a = new_array(n, 0x28);
    let origin = ((&raw const identity_matrix43).wrapping_add(0x24) as *const [u32; 3]).read();
    let mut i = 0;
    while i < n as isize {
        let k = a.offset(i * 0x28);
        (k as *mut i32).write(0);
        (k.add(4) as *mut [u32; 3]).write(origin);
        i += 1;
    }
    a
}

/// `anim_rot_key *skeleton_cb_new_rot_keys(int n) { return new anim_rot_key[n]; }`
/// anim_rot_key() { time = 0; } 0x14 bytes.
#[no_mangle]
pub unsafe extern "C" fn skeleton_cb_new_rot_keys(n: i32) -> *mut u8 {
    let a = new_array(n, 0x14);
    let mut i = 0;
    while i < n as isize {
        (a.offset(i * 0x14) as *mut i32).write(0);
        i += 1;
    }
    a
}

/// `anim_track *skeleton_cb_new_tracks(int n) { return new anim_track[n]; }`
#[no_mangle]
pub unsafe extern "C" fn skeleton_cb_new_tracks(n: i32) -> *mut u8 { new_array(n, 0x2c) }

/// `anim_vec_key *skeleton_cb_new_vec_keys(int n) { return new anim_vec_key[n]; }`
#[no_mangle]
pub unsafe extern "C" fn skeleton_cb_new_vec_keys(n: i32) -> *mut u8 { new_array(n, 0x10) }

/// `vim *skeleton_cb_new_vim() { return new vim; }`
#[no_mangle]
pub unsafe extern "C" fn skeleton_cb_new_vim() -> *mut u8 {
    extern "C" {  fn rs_object_life_vim_ctor(p: *mut u8); }
    #[inline(always)]
    unsafe fn rs_allocators_new(size: u64) -> *mut u8 { crate::allocators::rs_allocators_new(size).cast() }
    let v = rs_allocators_new(0x68);
    rs_object_life_vim_ctor(v);
    v
}

/// `void skeleton_cb_print_attempt(const char *buf) { printf("ATTEMPTING TO LOAD : %s\n", buf); }`
#[no_mangle]
pub unsafe extern "C" fn skeleton_cb_print_attempt(buf: *const c_char) {
    printf!(c"ATTEMPTING TO LOAD : %s\n".as_ptr(), buf);
}

/// `void skeleton_cb_print_morph_warning(const char *name) { printf("FILE ISN'T MVFREDUCED AND HAS MORPHING!!! %s\n", name); }`
#[no_mangle]
pub unsafe extern "C" fn skeleton_cb_print_morph_warning(name: *const c_char) {
    printf!(c"FILE ISN'T MVFREDUCED AND HAS MORPHING!!! %s\n".as_ptr(), name);
}

/// `void skeleton_cb_print_reloading(const char *name) { printf("RE-LOADING bitmaps for : %s\n", name); }`
#[no_mangle]
pub unsafe extern "C" fn skeleton_cb_print_reloading(name: *const c_char) {
    printf!(c"RE-LOADING bitmaps for : %s\n".as_ptr(), name);
}

/// `void skeleton_cb_print_shadow(int loaded) { if (loaded) printf("SHADOW LOADED!\n"); else printf("SHADOW FAILED TO LOAD!\n"); }`
#[no_mangle]
pub unsafe extern "C" fn skeleton_cb_print_shadow(loaded: i32) {
    printf!(if loaded != 0 { c"SHADOW LOADED!\n" } else { c"SHADOW FAILED TO LOAD!\n" }.as_ptr());
}

/// `void skeleton_cb_track_init_tangents(anim_track *t, int loop) { t->init_tangents(loop != 0); }`
#[no_mangle]
pub unsafe extern "C" fn skeleton_cb_track_init_tangents(t: *mut u8, looped: i32) {
    extern "C" { fn rs_engine_misc_init_tangents(t: *mut u8, lp: bool); }
    rs_engine_misc_init_tangents(t, looped != 0)
}

/// `new T[n]`: the count is sign-extended, and a size that does not fit 64 bits asks for the largest one (clang's code for the C++).
pub(super) unsafe fn new_array(n: i32, size: u64) -> *mut u8 {
    #[inline(always)]
    unsafe fn rs_allocators_new(size: u64) -> *mut u8 { crate::allocators::rs_allocators_new(size).cast() }
    rs_allocators_new((n as i64 as u64).checked_mul(size).unwrap_or(u64::MAX))
}

/// `delete p` of a type without a destructor.
pub(super) unsafe fn delete(p: *mut u8) {
    #[inline(always)]
    unsafe fn rs_allocators_delete(p: *mut u8) { crate::allocators::rs_allocators_delete(p.cast()) }
    if !p.is_null() {
        rs_allocators_delete(p)
    }
}

/// VSDK_ERROR(file, line, msg): `for (;;) DebugError(file, line, msg)`.
unsafe fn error(file: *const c_char, line: i32, msg: *const c_char) -> ! {
    extern "C" { fn rs_mem_time_DebugError(file: *const c_char, line: i32, msg: *const c_char); }
    loop {
        rs_mem_time_DebugError(file, line, msg)
    }
}

// vsdk/memory.cpp's memory report (0x512600 to 0x512640). Nothing in the game starts one (mem_report_file stays NULL), and no function that
// writes a line is reached; the bodies are here because the ported functions refer to them.
pub(super) unsafe fn mem_report_indent() {
    extern "C" { static mut mem_report_depth: i32; }
    mem_report_depth = mem_report_depth.wrapping_add(1);
}

pub(super) unsafe fn mem_report_unindent() {
    extern "C" { static mut mem_report_depth: i32; }
    mem_report_depth = mem_report_depth.wrapping_sub(1);
    if mem_report_depth < 0 {
        mem_report_depth = 0;
    }
}

/// `mem_report_line(label, fmt, ...)` with its text made: three spaces per level, the label, the text so that it ends at column 65.
pub(super) unsafe fn mem_report_line(label: *const c_char, text: *const c_char) {
    extern "C" { static mut mem_report_file: *mut core::ffi::c_void; static mut mem_report_depth: i32; }
    if mem_report_file.is_null() {
        return;
    }
    let mut len = core::ffi::CStr::from_ptr(label).count_bytes() as i32;
    let mut i = 0;
    while i < mem_report_depth {
        fprintf!(mem_report_file, c"   ".as_ptr());
        len += 3;
        i += 1;
    }
    fprintf!(mem_report_file, c"%s".as_ptr(), label);
    let pad = 65 - core::ffi::CStr::from_ptr(text).count_bytes() as i32 - len;
    i = 0;
    while i < pad {
        fprintf!(mem_report_file, c" ".as_ptr());
        i += 1;
    }
    fprintf!(mem_report_file, c"%s\n".as_ptr(), text);
}
