//! The callbacks of modern/rust_path_assets.cpp that shift or set arguments before they reach another module's Rust, or read a field, as Rust
//! (tools/glue-rewire.mjs --apply, kinds adjust and field; round 15, 2026-12-23). Compiled only with `retired_path_assets`, under which the C++
//! definitions are gone: the same symbol, so the module's declarations stay as they are. The offsets are the machine code's; the
//! comment is the C++ line.

/// `bool path_assets_File_read_bool(File *f, bool def) { return f->read_bool(0, def); }`: argument 2 = 0; argument 3 = argument 2.
#[no_mangle]
pub unsafe extern "C" fn path_assets_File_read_bool(a0: *mut u8, a1: bool) -> bool {
    extern "C" { fn rs_vfile_File_read_bool(a0: *mut u8, a1: i32, a2: bool) -> bool; }
    rs_vfile_File_read_bool(a0, 0, a1)
}

/// `int path_assets_File_read_int(File *f) { return f->read_int(0, 0); }`: argument 2 = 0; argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn path_assets_File_read_int(a0: *mut u8) -> i32 {
    extern "C" { fn rs_vfile_File_read_int(a0: *mut u8, a1: i32, a2: i32) -> i32; }
    rs_vfile_File_read_int(a0, 0, 0)
}

/// `short path_assets_File_read_int16(File *f) { return f->read_int16(0, 0); }`: argument 2 = 0; argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn path_assets_File_read_int16(a0: *mut u8) -> i16 {
    extern "C" { fn rs_vfile_File_read_int16(a0: *mut u8, a1: i32, a2: i16) -> i16; }
    rs_vfile_File_read_int16(a0, 0, 0)
}

/// `char path_assets_File_read_int8(File *f) { return f->read_int8(0, 0); }`: argument 2 = 0; argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn path_assets_File_read_int8(a0: *mut u8) -> i8 {
    extern "C" { fn rs_vfile_File_read_int8(a0: *mut u8, a1: i32, a2: i8) -> i8; }
    rs_vfile_File_read_int8(a0, 0, 0)
}

/// `unsigned int path_assets_File_read_uint(File *f) { return f->read_uint(0, 0); }`: argument 2 = 0; argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn path_assets_File_read_uint(a0: *mut u8) -> i32 {
    extern "C" { fn rs_vfile_File_read_uint(a0: *mut u8, a1: i32, a2: i32) -> i32; }
    rs_vfile_File_read_uint(a0, 0, 0)
}

/// `unsigned short path_assets_File_read_uint16(File *f) { return f->read_uint16(0, 0); }`: argument 2 = 0; argument 3 = 0.
#[no_mangle]
pub unsafe extern "C" fn path_assets_File_read_uint16(a0: *mut u8) -> u16 {
    extern "C" { fn rs_vfile_File_read_uint16(a0: *mut u8, a1: i32, a2: u16) -> u16; }
    rs_vfile_File_read_uint16(a0, 0, 0)
}

/// `int path_assets_cutscene_script_stringpool_length() { return cutscene_script_stringpool.GetLength(); }`: argument 1 = &cutscene_script_stringpool.
#[no_mangle]
pub unsafe extern "C" fn path_assets_cutscene_script_stringpool_length() -> i32 {
    extern "C" { static mut cutscene_script_stringpool: u8; fn rs_files_sp_get_length(a0: *mut u8) -> i32; }
    rs_files_sp_get_length(&raw mut cutscene_script_stringpool)
}

/// `const char *path_assets_effects_add_unique(const char *s) { return effects_string_pool.AddUnique(s); }`: argument 1 = &effects_string_pool; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn path_assets_effects_add_unique(a0: *mut u8) -> *mut u8 {
    extern "C" { static mut effects_string_pool: u8;  }
    #[inline(always)]
    unsafe fn rs_files_sp_add_unique(a0: *mut u8, a1: *mut u8) -> *mut u8 { crate::files::rs_files_sp_add_unique(a0.cast(), a1.cast_const()).cast_mut() }
    rs_files_sp_add_unique(&raw mut effects_string_pool, a0)
}

/// `const char *path_assets_script_anim_pool_add(const char *s) { return charinfo_script_anim_pool.Add(s); }`: argument 1 = &charinfo_script_anim_pool; argument 2 = argument 1.
#[no_mangle]
pub unsafe extern "C" fn path_assets_script_anim_pool_add(a0: *mut u8) -> *mut u8 {
    extern "C" { static mut charinfo_script_anim_pool: u8;  }
    #[inline(always)]
    unsafe fn rs_files_sp_add(a0: *mut u8, a1: *mut u8) -> *mut u8 { crate::files::rs_files_sp_add(a0.cast(), a1.cast_const()) }
    rs_files_sp_add(&raw mut charinfo_script_anim_pool, a0)
}

/// `int *path_assets_ca_preload_offsets() { return ca_preload_offsets; }`
#[no_mangle]
pub unsafe extern "C" fn path_assets_ca_preload_offsets() -> *mut u8 {
    extern "C" { static mut ca_preload_tbl: u8; }
    (&raw const ca_preload_tbl as i64) as *mut u8
}

/// `int path_assets_cutscene_path_id() { return cutscene_path_id; }`
#[no_mangle]
pub unsafe extern "C" fn path_assets_cutscene_path_id() -> i32 {
    extern "C" { static mut the_cutscene: u8; }
    ((((&raw const the_cutscene as i64) + 0x8) as *const u32).read() as i64) as i32
}

/// `const char *path_assets_level_filename() { return level_filename; }`
#[no_mangle]
pub unsafe extern "C" fn path_assets_level_filename() -> *mut u8 {
    extern "C" { static mut level_info: u8; }
    (&raw const level_info as i64) as *mut u8
}

/// `Character *path_assets_living_list() { return &living_list; }`
#[no_mangle]
pub unsafe extern "C" fn path_assets_living_list() -> *mut u8 {
    extern "C" { static mut living_list: u8; }
    (&raw const living_list as i64) as *mut u8
}

/// `void path_assets_TextFile_ParseString(TextFile *tf, char *buf, int max, char open, char close) { tf->ParseString(buf, max, open, close); }`: the result is dropped.
#[no_mangle]
pub unsafe extern "C" fn path_assets_TextFile_ParseString(a0: *mut u8, a1: *mut u8, a2: i32, a3: i8, a4: i8) {
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_parse_strings_ParseString(a0: *mut u8, a1: *mut u8, a2: i32, a3: i8, a4: i8) -> i32 { crate::parse_strings::rs_parse_strings_ParseString(a0.cast(), a1.cast(), a2, a3, a4) }
    rs_parse_strings_ParseString(a0, a1, a2, a3, a4);
}

// ---- Written by hand (round 15 stage 2, 2026-12-23): the C++ line stands above each; offsets from the compiler (offsetof, the retired build's defines) ----

/// `return ::operator new[](size);`
#[no_mangle]
pub unsafe extern "C" fn path_assets_operator_new_array(size: usize) -> *mut u8 {
    #[inline(always)]
    unsafe fn rs_allocators_new(size: u64) -> *mut u8 { crate::allocators::rs_allocators_new(size).cast() }
    rs_allocators_new(size as u64)
}

/// `return f->read(buf, len, 0, 0);`
#[no_mangle]
pub unsafe extern "C" fn path_assets_File_read(f: *mut u8, buf: *mut u8, len: i32) -> i32 {
    #[inline(always)] #[allow(non_snake_case)]
    unsafe fn rs_vfile_File_read(f: *mut u8, buf: *mut u8, len: i32, min_ver: i32, unused: i32) -> i32 { crate::vfile::rs_vfile_File_read(f.cast(), buf.cast(), len, min_ver, unused) }
    rs_vfile_File_read(f, buf, len, 0, 0)
}

/// `return f->read_float(0, 0);`
#[no_mangle]
pub unsafe extern "C" fn path_assets_File_read_float(f: *mut u8) -> f32 {
    extern "C" { fn rs_vfile_File_read_float(f: *mut u8, min_ver: i32, def: f32) -> f32; }
    rs_vfile_File_read_float(f, 0, 0.0)
}

/// `atexit(pathfinding_atexit_free);`
#[no_mangle]
pub unsafe extern "C" fn path_assets_atexit_pathfinding() {
    extern "C" {
        fn rs_path_assets_pathfinding_atexit_free();
        fn atexit(f: unsafe extern "C" fn()) -> i32;
    }
    atexit(rs_path_assets_pathfinding_atexit_free);
}

/// `return ca_preload_tbl.sizes;`
#[no_mangle]
pub unsafe extern "C" fn path_assets_ca_preload_sizes() -> *mut i32 {
    extern "C" { static mut ca_preload_tbl: [u8; 560]; }
    (&raw mut ca_preload_tbl).cast::<u8>().add(0x118).cast()
}

/// `return &cutscene_navpoints[i];`
#[no_mangle]
pub unsafe extern "C" fn path_assets_navpoint_at(i: i32) -> *mut u8 {
    extern "C" { static mut cutscene_navpoints: [u8; 24576]; }
    (&raw mut cutscene_navpoints).cast::<u8>().offset(i as isize * 0x30)
}

/// `return new skeleton(filename, name, is_state, unused, root_rotation);` (sizeof(skeleton) 0xd0; the class has no virtual table)
#[no_mangle]
pub unsafe extern "C" fn path_assets_skeleton_new(filename: *const u8, name: *const u8, is_state: bool, unused: i32, root_rotation: bool) -> *mut u8 {
    extern "C" {
        fn rs_object_life_skeleton_ctor(p: *mut u8, filename: *const u8, name: *const u8, is_state: bool, unused: i32, root_rotation: bool);
    }
    #[inline(always)]
    unsafe fn rs_allocators_new(size: u64) -> *mut u8 { crate::allocators::rs_allocators_new(size).cast() }
    let p = rs_allocators_new(0xd0);
    rs_object_life_skeleton_ctor(p, filename, name, is_state, unused, root_rotation);
    p
}

/// `ch->relocate(base);`: `frame = 0; done = 0; cursor = 0; ptr_relocate(this, base);` (`bytes`, bit 15 of the word at +0xa, stays).
#[no_mangle]
pub unsafe extern "C" fn path_assets_vfx_channel_relocate(ch: *mut u8, base: *mut u8) {
    let bits = ch.add(0xa).cast::<u16>();
    bits.write(bits.read() & 0x8000);
    ch.add(8).cast::<u16>().write(0);
    let data = ch.cast::<u32>();
    if data.read_unaligned() != 0 {
        data.write_unaligned(data.read_unaligned().wrapping_add(base as usize as u32));
    }
}

/// vsdk/effect_mem.cpp, effects_load_bases' first statements: `memset(effects_stream_slots, 0xff, ...); memset(effects_stream_slots_b, 0xff, ...);
/// memset(effect_base_stream_users, 0, ...); memset(effects_name_map, 0xff, ...); memset(effect_base_names, 0, ...);` and the order table. The two
/// file statics effects_name_map and effects_name_order have no reader (the retired build has no such object), so only the other three are set.
#[no_mangle]
pub unsafe extern "C" fn path_assets_effects_reset_statics() {
    extern "C" {
        static mut effects_stream_slots: [i32; 8];
        static mut effects_stream_slots_b: [i32; 6];
        static mut effect_base_stream_users: [u8; 192];
        static mut effect_base_names: [*const u8; 440];
    }
    effects_stream_slots = [-1; 8];
    effects_stream_slots_b = [-1; 6];
    effect_base_stream_users = [0; 192];
    effect_base_names = [core::ptr::null(); 440];
}

/// vsdk/effect_mem.cpp: `effects_string_pool.Init(effects_string_buffer, sizeof(effects_string_buffer), false);`
#[no_mangle]
pub unsafe extern "C" fn path_assets_effects_string_pool_init() {
    extern "C" {
        static mut effects_string_pool: [u8; 24];
        #[link_name = "vsdk_effect_mem$_ZL21effects_string_buffer"]
        static mut effects_string_buffer: [u8; 12288];
        fn rs_files_sp_init(sp: *mut u8, p: *mut u8, max_length: i32, allocated: bool);
    }
    rs_files_sp_init((&raw mut effects_string_pool).cast::<u8>(), (&raw mut effects_string_buffer).cast::<u8>(), 0x3000, false)
}
