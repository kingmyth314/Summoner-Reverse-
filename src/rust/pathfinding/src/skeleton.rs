//! Round 4 of the parallel Rust port (2026-12-15): vsdk/skeleton.cpp (the .vim meshes and the .mvf skeletons, Sum.exe
//! 0x543030-0x544a8d) and vsdk/character.cpp (the base characters, their skeletons, mesh slots and the preload index,
//! 0x540810-0x541952). Notes: src/rust/notes/skeleton.md. Glue: src/decomp/modern/rust_skeleton.cpp; header:
//! src/decomp/include/engine/rust/skeleton_rust.h.
//!
//! As the 64-bit experimental build compiles the two units (clang x64, `-ffp-eval-method=double`; read in its
//! assembly, 2026-12-15):
//! - `1.0f / 160.0f` and `1.0f / 30.0f` are folded in double (0.00625 and 1/30 as doubles; not in the trigger
//!   times, D27670), `2.54f`, `16383.0f` and
//!   `127.0f` are the floats widened; an explicit `(float)` of an int goes through float (cvtsi2ss), each product is
//!   evaluated in double and rounded once at the store, the cast or the argument;
//! - `(short)` / `(signed char)` of a float product is cvttsd2si to 32 bits, then the low bits (`glue::cvtt`);
//! - the file-format records (vim, skeleton, anim_track, the keys) hold 4-byte `__ptr32` pointers, and clang does
//!   their address arithmetic in 32 bits: here every such pointer is a `u32`, offset with wrapping 32-bit adds;
//! - `ca_character` and `ca_mesh` live in memory only and have 8-byte pointers (64-bit offsets).
//!
//! Calls out of the units go through `skeleton_cb_*` shims (the FileReader, File writes, the string pool, bitmaps,
//! mempools, the unit's own new / delete, printf and the fatal errors, the quaternion maths, anim_track, characterinfo,
//! the memory report, and the three functions left in C++ that the ported ones call: vim_load, vim_reload_bitmaps).
//! A ported function that calls another ported one calls the Rust directly.
//!
//! Index checks: none is added. Where the C++ indexes past an array (textures[6], vim_saved_bitmaps[20], lods[2],
//! the preload table's 70 entries, a LOD index of -1), the Rust does the same raw access and counts an event.
//! Uninitialised reads of the original settled under RUST_SKELETON (both sides, the C++ in the units): the start
//! quaternion of get_root_rotation (identity), the trigger name buffer of skeleton::read (zeros), the rotation of an
//! old-version key after a short read (zeros), the header of vim_load_file after a short read (zeros).

#![allow(clippy::missing_safety_doc)]

pub const F_COUNT: usize = 48;
// Event slots after the functions (the glue's report names them).
pub const E_ROOT_ROT_UNSET: usize = F_COUNT; // get_root_rotation: the start quaternion the original never writes
pub const E_TRIGGER_SHORT: usize = F_COUNT + 1; // skeleton::read: a trigger name read that failed or had no NUL in 255 bytes
pub const E_OLD_QUAT_SHORT: usize = F_COUNT + 2; // skeleton::read, version < 2: a short rotation read
pub const E_TEXTURES_RANGE: usize = F_COUNT + 3; // textures[] past 6, vim_saved_bitmaps past 20
pub const E_SLOT_FULL: usize = F_COUNT + 4; // character_create_base: the mesh slot table is full (NULL slot)
pub const E_LOD_RANGE: usize = F_COUNT + 5; // lods[] outside 0..1 (more than 2 names; reload_mesh with no current LOD)
pub const E_PRELOAD_RANGE: usize = F_COUNT + 6; // ca_preload_find with more than 70 entries
pub const E_READ_FAILED: usize = F_COUNT + 7; // skeleton::read returned false (a position key read failed)
pub const E_VIM_HEADER_SHORT: usize = F_COUNT + 8; // vim_read_header: the center's read failed (a short header)
pub const C_COUNT: usize = F_COUNT + 9;

rs_counters!(rs_skeleton_counters, SkeletonCounters, C_COUNT);

/// The pure arithmetic, testable without the game.
pub mod maths {
    #[inline(always)]
    pub fn w(x: f32) -> f64 {
        x as f64
    }
    /// 1.0f / 160.0f and 1.0f / 30.0f as clang folds them (in double).
    pub const TICK: f64 = 1.0 / 160.0;
    pub const THIRTIETH: f64 = 1.0 / 30.0;
    /// The trigger times' 1/30: the binary's float constant (0x581d60; D27670).
    pub const TRIGGER_THIRTIETH: f64 = (1.0f64 / 30.0) as f32 as f64;
    /// `float t = (float)(end - start) * (1.0f / 160.0f);`
    #[inline(always)]
    pub fn ticks_to_frames(end: i32, start: i32) -> f32 {
        (w(end.wrapping_sub(start) as f32) * TICK) as f32
    }
    /// The float argument `1.0f / (t * (1.0f / 30.0f))`.
    #[inline(always)]
    pub fn per_second(t: f32) -> f32 {
        (1.0 / (w(t) * THIRTIETH)) as f32
    }
    /// `(1.0f / (d * (1.0f / 30.0f))) * t`, one float argument.
    #[inline(always)]
    pub fn root_rotation_param(d: f32, t: f32) -> f32 {
        ((1.0 / (w(d) * THIRTIETH)) * w(t)) as f32
    }
    /// The trigger time of add_skeleton_trigger / set_skeleton_trigger_time: frames -> seconds -> frames -> ticks.
    #[inline(always)]
    pub fn trigger_ticks(frame: f32) -> i32 {
        let secs = (w(frame) * TRIGGER_THIRTIETH) as f32;
        let frames = secs * 30.0f32;
        crate::glue::cvtt(w(frames) * 160.0)
    }
    /// VIM_ALIGN16: `n += (n % 16 == 0) ? 0 : 16 - n % 16` (C's truncating %).
    #[inline(always)]
    pub fn align16(n: i32) -> i32 {
        let r = n.wrapping_rem(16);
        if r == 0 {
            n
        } else {
            n.wrapping_add(16 - r)
        }
    }
    /// `(T)(f * k)`: the product in double, cvttsd2si, the low bits.
    #[inline(always)]
    pub fn scaled(f: f32, k: f32) -> i32 {
        crate::glue::cvtt(w(f) * w(k))
    }
    /// `(float)fabs(x) < 0.0001f`.
    #[inline(always)]
    pub fn tiny(x: f32) -> bool {
        crate::glue::fabsf(x) < 0.0001f32
    }
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::maths::*;
    use super::*;
    use core::ffi::{c_char, c_void};
    use core::mem::{offset_of, size_of};
    use core::ptr::{addr_of_mut, null_mut};

    // ---- The mirrors (64-bit layouts; the C++ asserts the same numbers in skeleton_rust.h) ----------------------------

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct V3 {
        pub x: f32,
        pub y: f32,
        pub z: f32,
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct Quat {
        pub x: f32,
        pub y: f32,
        pub z: f32,
        pub w: f32,
    }
    #[repr(C)]
    pub struct Submesh {
        pub block: [u32; 6],
        pub _unk18: i32,
        pub vertex_extra: u32,
        pub size0: u16,
        pub size1: u16,
        pub size2: u16,
        pub size3: u16,
        pub size4: u16,
        pub size5: u16,
        pub size6: u16,
        pub _pad2e: u16,
    }
    #[repr(C)]
    pub struct Skin {
        pub num_bones: i32,
        pub bones: u32,
        pub _unk08: i32,
        pub num_ext: i32,
        pub ext: u32,
        pub root_bone: i32,
    }
    #[repr(C)]
    pub struct Vim {
        pub data_size: i32,
        pub data: u32,
        pub submeshes: u32,
        pub num_submeshes: u16,
        pub _pad0e: u16,
        pub textures: [i32; 6],
        pub num_textures: i32,
        pub flags: i32,
        pub num_vertices: i32,
        pub _unk34: i32,
        pub skin: Skin,
        pub center: V3,
        pub radius: f32,
        pub tags: u32,
        pub num_tags: i32,
    }
    #[repr(C)]
    pub struct VimHeader {
        pub version: i32,
        pub flags: i32,
        pub num_vertices: i32,
        pub num_submeshes: u16,
        pub _pad: u16,
        pub center: V3,
        pub radius: f32,
        pub data_size: i32,
    }
    #[repr(C)]
    pub struct Trigger {
        pub name: u32,
        pub time: i32,
    }
    #[repr(C)]
    pub struct Skeleton {
        pub rot_keys: u32,
        pub pos_keys: u32,
        pub filename: [u8; 0x40],
        pub num_rot_keys: i32,
        pub num_pos_keys: i32,
        pub next: u32,
        pub prev: u32,
        pub name: u32,
        pub is_state: u8,
        pub root_rotation: u8,
        pub _pad5e: [u8; 2],
        pub start: i32,
        pub end: i32,
        pub root_disp: V3,
        pub root_rot: Quat,
        pub num_bones: i32,
        pub bone_weights: u32,
        pub tracks: u32,
        pub num_morph_frames: i32,
        pub num_morphs: i32,
        pub morph_ids: u32,
        pub morphs: u32,
        pub fade_in: i32,
        pub fade_out: i32,
        pub triggers: [Trigger; 5],
    }
    #[repr(C)]
    pub struct Track {
        pub num_pos_keys: u16,
        pub num_rot_keys: u16,
        pub num_scale_keys: u16,
        pub _unk06: u16,
        pub pos_keys: u32,
        pub rot_keys: u32,
        pub rest: [u32; 7],
    }
    #[repr(C)]
    pub struct RotKey {
        pub time: i32,
        pub q: [i16; 4],
        pub tangent: [i8; 3],
        pub ease_in: i8,
        pub ease_out: i8,
        pub _pad: [u8; 3],
    }
    #[repr(C)]
    pub struct PosKey {
        pub time: i32,
        pub pos: V3,
        pub inn: V3,
        pub out: V3,
    }
    #[repr(C)]
    pub struct VecKey {
        pub time: i16,
        pub _pad: i16,
        pub v: V3,
    }
    #[repr(C)]
    pub struct Morph {
        pub num_keys: i16,
        pub _unk02: i16,
        pub keys: u32,
        pub _unk08: i16,
        pub _unk0a: i16,
    }
    #[repr(C)]
    pub struct Mesh {
        pub owner: *mut Character,
        pub skin: *mut Skin,
        pub filename: [u8; 0x20],
        pub vim: *mut Vim,
        pub shadow: *mut Vim,
    }
    #[repr(C)]
    pub struct Character {
        pub name: [u8; 0x44],
        pub flags: i32,
        pub num_anims: i32,
        pub saved_num_anims: i32,
        pub _unk050: i32,
        pub skeletons: [*mut Skeleton; 100],
        pub mesh: *mut Mesh,
        pub lods: [*mut Mesh; 2],
        pub _unk1f0: i32,
        pub pool: *mut c_void,
    }
    #[repr(C)]
    pub struct VertexWeights {
        pub bones: [u8; 4],
        pub weights: [u8; 4],
    }
    #[repr(C)]
    pub struct PreloadTable {
        pub offsets: [i32; 70],
        pub sizes: [i32; 70],
    }
    /// FileReader, File, Mempool, matrix: opaque (the shims use them).
    pub enum Reader {}
    pub enum File {}

    const _: () = {
        assert!(size_of::<Vim>() == 0x68 && offset_of!(Vim, textures) == 0x10 && offset_of!(Vim, num_textures) == 0x28);
        assert!(offset_of!(Vim, skin) == 0x38 && offset_of!(Vim, center) == 0x50 && offset_of!(Vim, tags) == 0x60);
        assert!(size_of::<VimHeader>() == 0x24 && offset_of!(VimHeader, center) == 0x10 && offset_of!(VimHeader, data_size) == 0x20);
        assert!(size_of::<Submesh>() == 0x30 && offset_of!(Submesh, vertex_extra) == 0x1c && offset_of!(Submesh, size0) == 0x20);
        assert!(size_of::<Skin>() == 0x18 && offset_of!(Skin, ext) == 0x10);
        assert!(size_of::<Skeleton>() == 0xd0 && offset_of!(Skeleton, num_rot_keys) == 0x48 && offset_of!(Skeleton, name) == 0x58);
        assert!(offset_of!(Skeleton, start) == 0x60 && offset_of!(Skeleton, root_disp) == 0x68 && offset_of!(Skeleton, root_rot) == 0x74);
        assert!(offset_of!(Skeleton, num_bones) == 0x84 && offset_of!(Skeleton, num_morph_frames) == 0x90);
        assert!(offset_of!(Skeleton, fade_in) == 0xa0 && offset_of!(Skeleton, triggers) == 0xa8);
        assert!(size_of::<Track>() == 0x2c && offset_of!(Track, pos_keys) == 8 && offset_of!(Track, rot_keys) == 0xc);
        assert!(size_of::<RotKey>() == 0x14 && offset_of!(RotKey, tangent) == 0xc && offset_of!(RotKey, ease_out) == 0x10);
        assert!(size_of::<PosKey>() == 0x28 && size_of::<VecKey>() == 0x10 && size_of::<Morph>() == 0xc);
        assert!(size_of::<Mesh>() == 0x40 && offset_of!(Mesh, filename) == 0x10 && offset_of!(Mesh, vim) == 0x30);
        assert!(size_of::<Character>() == 0x3a0 && offset_of!(Character, skeletons) == 0x58);
        assert!(offset_of!(Character, mesh) == 0x378 && offset_of!(Character, lods) == 0x380 && offset_of!(Character, pool) == 0x398);
        assert!(size_of::<PreloadTable>() == 0x230);
    };

    const VIM_VERSION: i32 = 6;
    const VIM_HAS_VERTEX_EXTRA: i32 = 1;
    const VIM_IN_MEMPOOL: i32 = 8;
    const MVF_SIGNATURE: i32 = 0x46564d56;
    const CA_LOADED: i32 = 1;
    const CA_KEEP_LOADED: i32 = 2;
    const CA_MESH_LOADED: i32 = 4;
    const CA_IN_MEMPOOL: i32 = 8;
    const CA_SKELETONS_LOCKED: i32 = 0x10;
    const CA_MAX_CHARACTERS: usize = 200;
    const CA_MAX_MESHES: usize = 205;

    // ---- C++ outside the units ------------------------------------------------------------------------------------------

    extern "C" {
        static mut skeleton_count: i32;
        static mut skeleton_count_limit: i32;
        static mut skeleton_mem_used: i32;
        static mut skeleton_mem_peak: i32;
        static mut skeleton_mem_limit: i32;
        static mut vim_saved_bitmaps: [i32; 20];
        static mut vim_saved_bitmap_count: i32;
        static mut ca_characters: [Character; CA_MAX_CHARACTERS];
        static mut ca_preload_slots: [Mesh; CA_MAX_MESHES];
        static mut ca_preload_loaded: i32;
        static mut ca_preload_count: i32;
        static mut ca_preload_data: [u8; 0x100000];
        static mut ca_preload_tbl: PreloadTable;
        static mut ca_num_characters: i32;
        static mut ca_num_characters_limit: i32;
        static mut ca_mem_used: i32;
        static mut ca_mem_peak: i32;
        static mut ca_mem_limit: i32;

        fn _stricmp(a: *const c_char, b: *const c_char) -> i32;

        // FileReader
        #[cfg_attr(feature = "retired_skeleton", link_name = "rs_vfile_FileReader_read_int")] fn skeleton_cb_rd_int(r: *mut Reader) -> i32;
        #[cfg_attr(feature = "retired_skeleton", link_name = "rs_vfile_FileReader_read_float")] fn skeleton_cb_rd_float(r: *mut Reader) -> f32;
        #[cfg_attr(feature = "retired_skeleton", link_name = "rs_vfile_FileReader_read_int16")] fn skeleton_cb_rd_int16(r: *mut Reader) -> i16;
        #[cfg_attr(feature = "retired_skeleton", link_name = "rs_vfile_FileReader_read_uint16")] fn skeleton_cb_rd_uint16(r: *mut Reader) -> u16;
        #[cfg_attr(feature = "retired_skeleton", link_name = "rs_vfile_FileReader_read_int8")] fn skeleton_cb_rd_int8(r: *mut Reader) -> i8;
        #[cfg_attr(feature = "retired_skeleton", link_name = "rs_vfile_FileReader_read_uint8")] fn skeleton_cb_rd_uint8(r: *mut Reader) -> u8;
        #[cfg_attr(feature = "retired_skeleton", link_name = "rs_vfile_FileReader_read_vector")] fn skeleton_cb_rd_vector(r: *mut Reader, out: *mut V3);
        #[cfg_attr(feature = "retired_skeleton", link_name = "rs_vfile_FileReader_read_quaternion")] fn skeleton_cb_rd_quaternion(r: *mut Reader, out: *mut Quat);
        #[cfg_attr(feature = "retired_skeleton", link_name = "rs_vfile_FileReader_read")] fn skeleton_cb_rd_bytes(r: *mut Reader, buf: *mut c_void, len: i32) -> i32;
        #[cfg_attr(feature = "retired_skeleton", link_name = "rs_vfile_FileReader_read_string")] fn skeleton_cb_rd_string(r: *mut Reader, buf: *mut c_char, max: i32);
        #[cfg_attr(feature = "retired_skeleton", link_name = "rs_vfile_FileReader_seek")] fn skeleton_cb_rd_seek(r: *mut Reader, offset: i32, origin: i32) -> i32;
        #[cfg_attr(feature = "retired_skeleton", link_name = "rs_vfile_FileReader_tell")] fn skeleton_cb_rd_tell(r: *mut Reader) -> i32;
        #[cfg_attr(feature = "retired_skeleton", link_name = "rs_vfile_FileReader_eof")] fn skeleton_cb_rd_eof(r: *mut Reader) -> i32;
        #[cfg_attr(feature = "retired_skeleton", link_name = "rs_vfile_FileReader_error")] fn skeleton_cb_rd_error(r: *mut Reader) -> i32;
        // File writes
        #[cfg_attr(feature = "retired_skeleton", link_name = "rs_vfile_File_write_int")] fn skeleton_cb_f_write_int(f: *mut File, v: i32);
        #[cfg_attr(feature = "retired_skeleton", link_name = "rs_vfile_File_write_uint16")] fn skeleton_cb_f_write_uint16(f: *mut File, v: u16);
        #[cfg_attr(feature = "retired_skeleton", link_name = "rs_vfile_File_write_vector")] fn skeleton_cb_f_write_vector(f: *mut File, v: *const V3);
        #[cfg_attr(feature = "retired_skeleton", link_name = "rs_vfile_File_write_float")] fn skeleton_cb_f_write_float(f: *mut File, v: f32);
        #[cfg_attr(feature = "retired_skeleton", link_name = "rs_vfile_File_write")] fn skeleton_cb_f_write(f: *mut File, buf: *const c_void, len: i32);
        #[cfg_attr(feature = "retired_skeleton", link_name = "rs_vfile_File_write_string_z")] fn skeleton_cb_f_write_string_z(f: *mut File, s: *const c_char);
        // bitmaps, string pool, mempools
        #[cfg_attr(feature = "retired_skeleton", link_name = "rs_bitmaps_get_filename")] fn skeleton_cb_bm_get_filename(bm: i32) -> *const c_char;
        #[cfg_attr(feature = "retired_skeleton", link_name = "rs_bitmaps_load")] fn skeleton_cb_bm_load(name: *const c_char, path_id: i32, arg: i32) -> i32;
        #[cfg_attr(feature = "retired_skeleton", link_name = "rs_bitmaps_replace_file")] fn skeleton_cb_bm_replace_file(bm: i32, name: *const c_char, path_id: i32) -> i32;
        fn skeleton_cb_add_unique(s: *const c_char) -> *const c_char;
        fn skeleton_cb_pool_allocate(n: i32);
        fn skeleton_cb_pool_release();
        fn skeleton_cb_is_mempool_active() -> i32;
        #[cfg_attr(feature = "retired_skeleton", link_name = "rs_allocators_set_current_mempool")] fn skeleton_cb_set_current_mempool(p: *mut c_void);
        fn skeleton_cb_mempool_reset(p: *mut c_void);
        // the units' new / delete expressions
        fn skeleton_cb_new_vim() -> *mut Vim;
        fn skeleton_cb_delete_vim(p: *mut Vim);
        fn skeleton_cb_new_bytes(n: i32) -> *mut u8;
        fn skeleton_cb_delete_bytes(p: *mut u8);
        fn skeleton_cb_new_tracks(n: i32) -> *mut Track;
        fn skeleton_cb_new_rot_keys(n: i32) -> *mut RotKey;
        fn skeleton_cb_new_pos_keys(n: i32) -> *mut PosKey;
        fn skeleton_cb_new_ints(n: i32) -> *mut i32;
        fn skeleton_cb_new_morphs(n: i32) -> *mut Morph;
        fn skeleton_cb_new_vec_keys(n: i32) -> *mut VecKey;
        fn skeleton_cb_delete_skeleton(s: *mut Skeleton);
        // prints, fatal errors (these never return), progress
        fn skeleton_cb_progress();
        fn skeleton_cb_print_morph_warning(name: *const c_char);
        fn skeleton_cb_print_attempt(buf: *const c_char);
        fn skeleton_cb_print_shadow(loaded: i32);
        fn skeleton_cb_print_reloading(name: *const c_char);
        fn skeleton_cb_error_skeleton_memory() -> !;
        fn skeleton_cb_error_no_character_room(name: *const c_char) -> !;
        fn skeleton_cb_error_cannot_load(name: *const c_char) -> !;
        // quaternion maths, anim_track
        #[cfg_attr(feature = "retired_skeleton", link_name = "rs_vq_q_normalize")] fn skeleton_cb_q_normalize(q: *mut Quat);
        #[cfg_attr(feature = "retired_skeleton", link_name = "rs_vq_q_to_matrix_b")] fn skeleton_cb_q_to_matrix_b(q: *const Quat, out: *mut c_void);
        #[cfg_attr(feature = "retired_skeleton", link_name = "rs_vq_q_slerp")] fn skeleton_cb_q_slerp(out: *mut Quat, a: *const Quat, b: *const Quat, t: f32);
        fn skeleton_cb_track_init_tangents(t: *mut Track, looped: i32);
        // characterinfo, the file names, the memory report
        #[cfg_attr(feature = "retired_skeleton", link_name = "rs_characterinfo_charinfo_find_by_name")] fn skeleton_cb_charinfo_find_by_name(name: *const c_char) -> i32;
        fn skeleton_cb_charinfo_flags(index: i32) -> i32;
        #[cfg_attr(feature = "retired_skeleton", link_name = "rs_vfile_file_strip_ext")] fn skeleton_cb_file_strip_ext(out: *mut c_char, name: *const c_char);
        fn skeleton_cb_mem_indent();
        fn skeleton_cb_mem_unindent();
        fn skeleton_cb_mem_line_empty(label: *const c_char);
        fn skeleton_cb_mem_line_int(label: *const c_char, v: i32);
        // the functions left in C++ (File locals) that the ported ones call
        #[cfg_attr(feature = "retired_skeleton", link_name = "rs_path_assets_vim_load")] fn skeleton_cb_vim_load(name: *const c_char, arg: i32) -> *mut Vim;
        #[cfg_attr(feature = "retired_skeleton", link_name = "rs_path_assets_vim_reload_bitmaps")] fn skeleton_cb_vim_reload_bitmaps(name: *const c_char, mesh: *mut Vim);
    }

    // ---- Small helpers ---------------------------------------------------------------------------------------------------

    /// A `__ptr32` pointer plus a byte offset, in 32 bits as clang computes it.
    #[inline(always)]
    fn p32<T>(base: u32, byte_off: u32) -> *mut T {
        base.wrapping_add(byte_off) as usize as *mut T
    }
    /// Stores a pointer into a `__ptr32` field (the low 32 bits).
    #[inline(always)]
    fn to32<T>(p: *const T) -> u32 {
        p as usize as u32
    }
    #[inline(always)]
    fn cs(s: &[u8]) -> *const c_char {
        s.as_ptr() as *const c_char
    }
    unsafe fn strlen(p: *const u8) -> usize {
        let mut n = 0;
        while *p.add(n) != 0 {
            n += 1;
        }
        n
    }
    unsafe fn strcmp(a: *const u8, b: *const u8) -> i32 {
        let mut i = 0;
        loop {
            let (x, y) = (*a.add(i), *b.add(i));
            if x != y {
                return x as i32 - y as i32;
            }
            if x == 0 {
                return 0;
            }
            i += 1;
        }
    }
    unsafe fn strcpy(dst: *mut u8, src: *const u8) {
        let mut i = 0;
        loop {
            let c = *src.add(i);
            *dst.add(i) = c;
            if c == 0 {
                return;
            }
            i += 1;
        }
    }
    unsafe fn strcat(dst: *mut u8, src: *const u8) {
        strcpy(dst.add(strlen(dst)), src);
    }
    #[inline(always)]
    unsafe fn texture_slot(mesh: *mut Vim, i: i32) -> *mut i32 {
        (addr_of_mut!((*mesh).textures) as *mut i32).wrapping_offset(i as isize)
    }
    #[inline(always)]
    unsafe fn lod_slot(c: *mut Character, i: i32) -> *mut *mut Mesh {
        (addr_of_mut!((*c).lods) as *mut *mut Mesh).wrapping_offset(i as isize)
    }
    #[inline(always)]
    unsafe fn skel_slot(c: *mut Character, i: i32) -> *mut *mut Skeleton {
        (addr_of_mut!((*c).skeletons) as *mut *mut Skeleton).wrapping_offset(i as isize)
    }
    #[inline(always)]
    unsafe fn character(i: usize) -> *mut Character {
        (addr_of_mut!(ca_characters) as *mut Character).add(i)
    }
    #[inline(always)]
    unsafe fn mesh_slot(i: usize) -> *mut Mesh {
        (addr_of_mut!(ca_preload_slots) as *mut Mesh).add(i)
    }

    // ==== skeleton.cpp ======================================================================================================

    // 0x543030
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_ui_stub_ret_543030() {
        count(0);
    }

    // 0x543040
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_vim_alloc() -> *mut Vim {
        count(1);
        let mesh = skeleton_cb_new_vim();
        (*mesh).flags = 0;
        if skeleton_cb_is_mempool_active() != 0 {
            (*mesh).flags |= VIM_IN_MEMPOOL;
        }
        mesh
    }

    // 0x5430b0
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_vim_free(mesh: *mut Vim) {
        count(2);
        if !mesh.is_null() && (*mesh).data != 0 && (*mesh).flags & VIM_IN_MEMPOOL == 0 {
            skeleton_cb_delete_bytes((*mesh).data as usize as *mut u8);
            skeleton_cb_delete_vim(mesh);
        }
    }

    // 0x543230
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_vim_write_header(mesh: *mut Vim, f: *mut File) -> i32 {
        count(3);
        let m = &mut *mesh;
        skeleton_cb_f_write_int(f, VIM_VERSION);
        skeleton_cb_f_write_int(f, m.flags);
        skeleton_cb_f_write_int(f, m.num_vertices);
        skeleton_cb_f_write_uint16(f, m.num_submeshes);
        skeleton_cb_f_write_vector(f, &m.center);
        skeleton_cb_f_write_float(f, m.radius);
        skeleton_cb_f_write_int(f, m.data_size);
        skeleton_cb_f_write(f, m.data as usize as *const c_void, m.data_size);
        skeleton_cb_f_write_int(f, m._unk34);
        let mut i = 0i32;
        while i < (*mesh).num_submeshes as i32 {
            let sm = p32::<Submesh>((*mesh).submeshes, (i as u32).wrapping_mul(0x30));
            skeleton_cb_f_write_uint16(f, (*sm).size0);
            skeleton_cb_f_write_uint16(f, (*sm).size1);
            skeleton_cb_f_write_uint16(f, (*sm).size2);
            skeleton_cb_f_write_uint16(f, (*sm).size3);
            skeleton_cb_f_write_uint16(f, (*sm).size6);
            skeleton_cb_f_write_uint16(f, (*sm).size5);
            skeleton_cb_f_write_uint16(f, (*sm).size4);
            i += 1;
        }
        skeleton_cb_f_write_int(f, (*mesh).skin.num_bones);
        skeleton_cb_f_write_int(f, (*mesh).skin.root_bone);
        skeleton_cb_f_write_int(f, (*mesh).skin.num_ext);
        i = 0;
        while i < (*mesh).skin.num_ext {
            let e = p32::<u32>((*mesh).skin.ext, (i as u32).wrapping_mul(0x38));
            skeleton_cb_f_write_string_z(f, *e as usize as *const c_char);
            i += 1;
        }
        skeleton_cb_f_write_int(f, (*mesh).num_tags);
        skeleton_cb_f_write_int(f, (*mesh).num_textures);
        i = 0;
        while i < (*mesh).num_textures {
            if i >= 6 {
                count(E_TEXTURES_RANGE);
            }
            let bm_name = skeleton_cb_bm_get_filename(*texture_slot(mesh, i));
            if bm_name.is_null() {
                return 0;
            }
            skeleton_cb_f_write_string_z(f, bm_name);
            i += 1;
        }
        1
    }

    unsafe fn vim_read_header(r: *mut Reader, hdr: *mut VimHeader) {
        count(4);
        (*hdr).version = skeleton_cb_rd_int(r);
        if (*hdr).version < VIM_VERSION {
            return;
        }
        (*hdr).flags = skeleton_cb_rd_int(r);
        (*hdr).num_vertices = skeleton_cb_rd_int(r);
        (*hdr).num_submeshes = skeleton_cb_rd_uint16(r);
        let before = skeleton_cb_rd_tell(r);
        skeleton_cb_rd_vector(r, addr_of_mut!((*hdr).center));
        if skeleton_cb_rd_tell(r).wrapping_sub(before) != 12 {
            count(E_VIM_HEADER_SHORT);
        }
        (*hdr).radius = skeleton_cb_rd_float(r);
        (*hdr).data_size = skeleton_cb_rd_int(r);
    }
    // 0x5433d0
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_vim_read_header(r: *mut Reader, hdr: *mut VimHeader) {
        vim_read_header(r, hdr)
    }

    unsafe fn vim_read(r: *mut Reader, mesh: *mut Vim, reload: i32, bm_arg: i32, hdr: *mut VimHeader) -> i32 {
        count(5);
        let mut offset: i32 = 0;
        let mut name = [0u8; 128];
        if reload != 0 {
            skeleton_cb_rd_seek(r, (*hdr).data_size, 1);
        } else {
            (*mesh).data = 0;
            (*mesh).submeshes = 0;
            (*mesh).flags |= (*hdr).flags;
            (*mesh).num_vertices = (*hdr).num_vertices;
            (*mesh).num_submeshes = (*hdr).num_submeshes;
            (*mesh).center = (*hdr).center;
            (*mesh).radius = (*hdr).radius;
            (*mesh).data_size = (*hdr).data_size;
            (*mesh).data = to32(skeleton_cb_new_bytes((*mesh).data_size));
            if (*mesh).data == 0 {
                return 0;
            }
            skeleton_cb_rd_bytes(r, (*mesh).data as usize as *mut c_void, (*mesh).data_size);
            (*mesh).submeshes = (*mesh).data;
            offset = ((*mesh).num_submeshes as i32).wrapping_mul(0x30);
            offset = align16(offset);
        }

        let unk34 = skeleton_cb_rd_int(r);
        if reload == 0 {
            (*mesh)._unk34 = unk34;
        }

        let mut i = 0i32;
        while i < (*mesh).num_submeshes as i32 {
            let s0 = skeleton_cb_rd_uint16(r);
            let s1 = skeleton_cb_rd_uint16(r);
            let s2 = skeleton_cb_rd_uint16(r);
            let s3 = skeleton_cb_rd_uint16(r);
            let s6 = skeleton_cb_rd_uint16(r);
            let s5 = skeleton_cb_rd_uint16(r);
            let s4 = skeleton_cb_rd_uint16(r);
            if reload == 0 {
                let sm = p32::<Submesh>((*mesh).submeshes, (i as u32).wrapping_mul(0x30));
                (*sm).size0 = s0;
                (*sm).size1 = s1;
                (*sm).size2 = s2;
                (*sm).size3 = s3;
                (*sm).size6 = s6;
                (*sm).size5 = s5;
                (*sm).size4 = s4;
                let data = (*mesh).data;
                (*sm).block[0] = data.wrapping_add(offset as u32);
                offset = offset.wrapping_add((*sm).size2 as i32);
                offset = align16(offset);
                (*sm).block[1] = data.wrapping_add(offset as u32);
                offset = offset.wrapping_add((*sm).size2 as i32);
                offset = align16(offset);
                (*sm).block[2] = data.wrapping_add(offset as u32);
                offset = offset.wrapping_add((*sm).size4 as i32);
                offset = align16(offset);
                (*sm).block[3] = data.wrapping_add(offset as u32);
                offset = offset.wrapping_add((*sm).size3 as i32);
                offset = align16(offset);
                (*sm).block[4] = data.wrapping_add(offset as u32);
                offset = offset.wrapping_add((*sm).size6 as i32);
                offset = align16(offset);
                if (*sm).size5 > 0 {
                    (*sm).block[5] = data.wrapping_add(offset as u32);
                    offset = offset.wrapping_add((*sm).size5 as i32);
                    offset = align16(offset);
                }
                (*sm).vertex_extra = 0;
                if (*mesh).flags & VIM_HAS_VERTEX_EXTRA != 0 {
                    (*sm).vertex_extra = data.wrapping_add(offset as u32);
                    offset = offset.wrapping_add((*hdr).num_vertices.wrapping_mul(2));
                    offset = align16(offset);
                }
            }
            i += 1;
        }

        let num_bones = skeleton_cb_rd_int(r);
        let root_bone = skeleton_cb_rd_int(r);
        let num_ext = skeleton_cb_rd_int(r);
        if reload != 0 {
            i = 0;
            while i < (*mesh).skin.num_ext {
                skeleton_cb_rd_string(r, name.as_mut_ptr() as *mut c_char, 0x7f);
                i += 1;
            }
        } else {
            (*mesh).skin.num_bones = num_bones;
            if num_bones > 0 {
                (*mesh).skin.bones = (*mesh).data.wrapping_add(offset as u32);
                offset = offset.wrapping_add(num_bones.wrapping_mul(0xa0));
            }
            (*mesh).skin.num_ext = num_ext;
            (*mesh).skin.root_bone = root_bone;
            if num_ext > 0 {
                (*mesh).skin.ext = (*mesh).data.wrapping_add(offset as u32);
                offset = offset.wrapping_add(num_ext.wrapping_mul(0x38));
                i = 0;
                while i < (*mesh).skin.num_ext {
                    skeleton_cb_rd_string(r, name.as_mut_ptr() as *mut c_char, 0x7f);
                    let e = p32::<u32>((*mesh).skin.ext, (i as u32).wrapping_mul(0x38));
                    *e = to32(skeleton_cb_add_unique(name.as_ptr() as *const c_char));
                    i += 1;
                }
            }
        }

        let num_tags = skeleton_cb_rd_int(r);
        if reload == 0 {
            (*mesh).num_tags = num_tags;
            (*mesh).tags = 0;
            if num_tags != 0 {
                (*mesh).tags = (*mesh).data.wrapping_add(offset as u32);
            }
        }

        (*mesh).num_textures = skeleton_cb_rd_int(r);
        i = 0;
        while i < (*mesh).num_textures {
            let mut texname = [0u8; 512];
            skeleton_cb_rd_string(r, texname.as_mut_ptr() as *mut c_char, 0x1ff);
            if i >= 6 {
                count(E_TEXTURES_RANGE);
            }
            *texture_slot(mesh, i) = skeleton_cb_bm_load(texname.as_ptr() as *const c_char, -1, bm_arg);
            i += 1;
        }
        1
    }
    // 0x543430
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_vim_read(r: *mut Reader, mesh: *mut Vim, reload: i32, bm_arg: i32,
                                                  hdr: *mut VimHeader) -> i32 {
        vim_read(r, mesh, reload, bm_arg, hdr)
    }

    // 0x5438b0
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_vim_load_file(r: *mut Reader, bm_arg: i32) -> *mut Vim {
        count(6);
        let mut hdr: VimHeader = core::mem::zeroed();
        let mesh = rs_skeleton_vim_alloc();
        if mesh.is_null() {
            return null_mut();
        }
        vim_read_header(r, &mut hdr);
        if hdr.version < VIM_VERSION {
            return null_mut();
        }
        if vim_read(r, mesh, 0, bm_arg, &mut hdr) != 0 {
            mesh
        } else {
            null_mut()
        }
    }

    // 0x543bb0
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_vim_copy_bitmaps(dst: *mut Vim, src: *const Vim) {
        count(7);
        let mut i = 0i32;
        while i < (*src).num_textures {
            if i >= 6 {
                count(E_TEXTURES_RANGE);
            }
            *texture_slot(dst, i) = *texture_slot(src as *mut Vim, i);
            i += 1;
        }
    }

    unsafe fn vim_save_bitmaps(mesh: *const Vim) {
        count(8);
        let saved = addr_of_mut!(vim_saved_bitmaps) as *mut i32;
        let mut i = 0i32;
        while i < (*mesh).num_textures {
            if i >= 6 {
                count(E_TEXTURES_RANGE);
            }
            *saved.wrapping_offset(i as isize) = *texture_slot(mesh as *mut Vim, i);
            i += 1;
        }
        vim_saved_bitmap_count = (*mesh).num_textures;
    }
    // 0x543bd0
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_vim_save_bitmaps(mesh: *const Vim) {
        vim_save_bitmaps(mesh)
    }

    unsafe fn vim_restore_bitmaps(mesh: *mut Vim) {
        count(9);
        let n = vim_saved_bitmap_count;
        if n > 0 {
            if n > 6 {
                count(E_TEXTURES_RANGE);
            }
            core::ptr::copy_nonoverlapping(addr_of_mut!(vim_saved_bitmaps) as *const u8,
                                           texture_slot(mesh, 0) as *mut u8, (n as usize).wrapping_mul(4));
        }
    }
    // 0x543c00
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_vim_restore_bitmaps(mesh: *mut Vim) {
        vim_restore_bitmaps(mesh)
    }

    // 0x543c20
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_vim_find_tag(mesh: *mut Vim, name: *const c_char) -> i32 {
        count(10);
        if !mesh.is_null() {
            let mut i = 0i32;
            while i < (*mesh).num_tags {
                let tag = p32::<c_char>((*mesh).tags, (i as u32).wrapping_mul(0x60));
                if _stricmp(name, tag) == 0 {
                    return i;
                }
                i += 1;
            }
        }
        -1
    }

    // 0x543c70
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_vim_get_tag_transform(mesh: *mut Vim, index: i32, pos: *mut V3,
                                                               orient: *mut c_void) {
        count(11);
        if !mesh.is_null() && index >= 0 && index < (*mesh).num_tags {
            let tag = (*mesh).tags.wrapping_add((index as u32).wrapping_mul(0x60));
            *pos = *p32::<V3>(tag, 0x54);
            skeleton_cb_q_to_matrix_b(p32::<Quat>(tag, 0x44), orient);
        }
    }

    unsafe fn vim_bitmaps_loaded(mesh: *mut Vim) -> i32 {
        count(12);
        if mesh.is_null() {
            return 0;
        }
        let mut i = 0i32;
        while i < (*mesh).num_textures {
            if *texture_slot(mesh, i) <= 0 {
                return 0;
            }
            i += 1;
        }
        1
    }
    // 0x543cd0
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_vim_bitmaps_loaded(mesh: *mut Vim) -> i32 {
        vim_bitmaps_loaded(mesh)
    }

    // 0x543fc0: the root displacement per second.
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_get_root_velocity(s: *mut Skeleton, out: *mut V3) {
        count(13);
        let t = ticks_to_frames((*s).end, (*s).start);
        let k = per_second(t);
        let d = (*s).root_disp;
        *out = V3 { x: d.x * k, y: d.y * k, z: d.z * k };
    }

    // 0x544010 (no direct call). The start quaternion: settled to the identity (see the head comment).
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_get_root_rotation(s: *mut Skeleton, out: *mut Quat, t: f32) {
        count(14);
        count(E_ROOT_ROT_UNSET);
        let d = ticks_to_frames((*s).end, (*s).start);
        let from = Quat { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };
        skeleton_cb_q_slerp(out, &from, addr_of_mut!((*s).root_rot), root_rotation_param(d, t));
        skeleton_cb_q_normalize(out);
    }

    // 0x544090: reads an .mvf; false only when a position key track fails to read.
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_read(s: *mut Skeleton, r: *mut Reader, name: *const c_char, _path_id: i32) -> bool {
        count(15);
        let ok = skeleton_read(s, r, name);
        if !ok {
            count(E_READ_FAILED);
        }
        ok
    }
    unsafe fn skeleton_read(s: *mut Skeleton, r: *mut Reader, name: *const c_char) -> bool {
        let s = &mut *s;
        let version: i32;
        skeleton_cb_progress();
        s.start = skeleton_cb_rd_int(r);
        if s.start == MVF_SIGNATURE {
            version = skeleton_cb_rd_int(r);
            s.start = skeleton_cb_rd_int(r);
        } else {
            version = 0;
        }
        s.end = skeleton_cb_rd_int(r);

        skeleton_cb_rd_quaternion(r, &mut s.root_rot);
        if tiny(s.root_rot.x) {
            s.root_rot.x = 0.0;
        }
        if tiny(s.root_rot.y) {
            s.root_rot.y = 0.0;
        }
        if tiny(s.root_rot.z) {
            s.root_rot.z = 0.0;
        }
        skeleton_cb_q_normalize(&mut s.root_rot);

        skeleton_cb_rd_vector(r, &mut s.root_disp);
        if tiny(s.root_disp.x) {
            s.root_disp.x = 0.0;
        }
        s.root_disp.y = 0.0;
        if tiny(s.root_disp.z) {
            s.root_disp.z = 0.0;
        }

        s.num_bones = skeleton_cb_rd_int(r);
        if s.num_bones > 0 {
            s.bone_weights = to32(skeleton_cb_new_bytes(s.num_bones));
            s.tracks = to32(skeleton_cb_new_tracks(s.num_bones));
            skeleton_mem_used = skeleton_mem_used.wrapping_add(s.num_bones.wrapping_add(s.num_bones.wrapping_mul(0x2c)));
        }

        if version >= 5 {
            s.num_rot_keys = skeleton_cb_rd_int(r);
            s.num_pos_keys = skeleton_cb_rd_int(r);
        } else {
            // Count the keys: old rotation keys are 0x28 (version 0/1) or 0x24 bytes.
            let pos = skeleton_cb_rd_tell(r);
            let mut i = 0i32;
            while i < s.num_bones {
                skeleton_cb_rd_uint8(r);
                let nrot = skeleton_cb_rd_int(r);
                if version >= 2 {
                    skeleton_cb_rd_seek(r, nrot.wrapping_mul(0x24), 1);
                } else {
                    skeleton_cb_rd_seek(r, nrot.wrapping_mul(0x28), 1);
                }
                let key_size = size_of::<PosKey>() as i32;
                let npos = skeleton_cb_rd_int(r);
                if i != s.num_bones.wrapping_sub(1) {
                    skeleton_cb_rd_seek(r, npos.wrapping_mul(key_size), 1);
                }
                s.num_rot_keys = s.num_rot_keys.wrapping_add(nrot);
                s.num_pos_keys = s.num_pos_keys.wrapping_add(npos);
                i += 1;
            }
            skeleton_cb_rd_seek(r, pos, 0);
        }

        s.rot_keys = to32(skeleton_cb_new_rot_keys(s.num_rot_keys));
        s.pos_keys = to32(skeleton_cb_new_pos_keys(s.num_pos_keys));
        skeleton_mem_used = skeleton_mem_used
            .wrapping_add(s.num_rot_keys.wrapping_mul(0x14).wrapping_add(s.num_pos_keys.wrapping_mul(0x28)));

        let mut rot_used = 0i32;
        let mut pos_used = 0i32;
        let mut i = 0i32;
        while i < s.num_bones {
            *p32::<u8>(s.bone_weights, i as u32) = skeleton_cb_rd_uint8(r);
            let t = p32::<Track>(s.tracks, (i as u32).wrapping_mul(0x2c));
            core::ptr::write_bytes(t as *mut u8, 0, size_of::<Track>());

            (*t).num_rot_keys = skeleton_cb_rd_int(r) as u16;
            if (*t).num_rot_keys > 0 {
                (*t).rot_keys = s.rot_keys.wrapping_add((rot_used as u32).wrapping_mul(0x14));
                rot_used = rot_used.wrapping_add((*t).num_rot_keys as i32);
                let mut k = 0i32;
                while k < (*t).num_rot_keys as i32 {
                    let key = p32::<RotKey>((*t).rot_keys, (k as u32).wrapping_mul(0x14));
                    (*key).time = skeleton_cb_rd_int(r);
                    if version >= 5 {
                        (*key).q[0] = skeleton_cb_rd_int16(r);
                        (*key).q[1] = skeleton_cb_rd_int16(r);
                        (*key).q[2] = skeleton_cb_rd_int16(r);
                        (*key).q[3] = skeleton_cb_rd_int16(r);
                        for _ in 0..8 {
                            skeleton_cb_rd_int16(r);
                        }
                        (*key).ease_in = skeleton_cb_rd_int8(r);
                        (*key).ease_out = skeleton_cb_rd_int8(r);
                    } else if version >= 2 {
                        (*key).q[0] = skeleton_cb_rd_int16(r);
                        (*key).q[1] = skeleton_cb_rd_int16(r);
                        (*key).q[2] = skeleton_cb_rd_int16(r);
                        (*key).q[3] = skeleton_cb_rd_int16(r);
                        for _ in 0..8 {
                            skeleton_cb_rd_int16(r);
                        }
                        (*key).ease_in = scaled(skeleton_cb_rd_float(r), 2.54f32) as i8;
                        (*key).ease_out = scaled(skeleton_cb_rd_float(r), 2.54f32) as i8;
                    } else {
                        let mut q = Quat { x: 0.0, y: 0.0, z: 0.0, w: 0.0 };
                        let before = skeleton_cb_rd_tell(r);
                        skeleton_cb_rd_quaternion(r, &mut q);
                        if skeleton_cb_rd_tell(r).wrapping_sub(before) != 16 {
                            count(E_OLD_QUAT_SHORT);
                        }
                        skeleton_cb_q_normalize(&mut q);
                        (*key).q[0] = scaled(q.x, 16383.0) as i16;
                        (*key).q[1] = scaled(q.y, 16383.0) as i16;
                        (*key).q[2] = scaled(q.z, 16383.0) as i16;
                        (*key).q[3] = scaled(q.w, 16383.0) as i16;
                        (*key).tangent[0] = scaled(skeleton_cb_rd_float(r), 127.0) as i8;
                        (*key).tangent[1] = scaled(skeleton_cb_rd_float(r), 127.0) as i8;
                        (*key).tangent[2] = scaled(skeleton_cb_rd_float(r), 127.0) as i8;
                        (*key).ease_in = scaled(skeleton_cb_rd_float(r), 2.54f32) as i8;
                        (*key).ease_out = scaled(skeleton_cb_rd_float(r), 2.54f32) as i8;
                    }
                    k += 1;
                }
            }

            (*t).num_pos_keys = skeleton_cb_rd_int(r) as u16;
            if (*t).num_pos_keys > 0 {
                (*t).pos_keys = s.pos_keys.wrapping_add((pos_used as u32).wrapping_mul(0x28));
                pos_used = pos_used.wrapping_add((*t).num_pos_keys as i32);
                if read_tag_records(r, (*t).pos_keys as usize as *mut PosKey, (*t).num_pos_keys as u32) != 0 {
                    return false;
                }
            }
            if version < 2 {
                skeleton_cb_track_init_tangents(t, 1);
            }
            i += 1;
        }

        if skeleton_cb_rd_eof(r) != 0 {
            let f = s.end.wrapping_sub(s.start).wrapping_div(5);
            s.fade_in = f;
            s.fade_out = f;
            for k in 0..5 {
                s.triggers[k].name = 0;
                s.triggers[k].time = s.start;
            }
        } else {
            s.fade_in = skeleton_cb_rd_int(r).wrapping_mul(160);
            s.fade_out = skeleton_cb_rd_int(r).wrapping_mul(160);
            for k in 0..5 {
                let mut buf = [0u8; 256];
                let got = skeleton_cb_rd_bytes(r, buf.as_mut_ptr() as *mut c_void, 0xff);
                if got != 0xff || !buf[..255].contains(&0) {
                    count(E_TRIGGER_SHORT);
                }
                if strlen(buf.as_ptr()) != 0 {
                    s.triggers[k].name = to32(skeleton_cb_add_unique(buf.as_ptr() as *const c_char));
                } else {
                    s.triggers[k].name = 0;
                }
                s.triggers[k].time = skeleton_cb_rd_int(r);
            }
            if version >= 4 {
                s.num_morphs = skeleton_cb_rd_int(r);
                s.num_morph_frames = skeleton_cb_rd_int(r);
                if s.num_morphs != 0 && s.num_morph_frames != 0 {
                    if version < 8 && !name.is_null() {
                        skeleton_cb_print_morph_warning(name);
                    }
                    s.morph_ids = to32(skeleton_cb_new_ints(s.num_morphs));
                    s.morphs = to32(skeleton_cb_new_morphs(s.num_morphs));
                    skeleton_mem_used = skeleton_mem_used.wrapping_add(s.num_morphs.wrapping_mul(16));
                    let mut m = 0i32;
                    while m < s.num_morphs {
                        let id = p32::<i32>(s.morph_ids, (m as u32).wrapping_mul(4));
                        if version < 8 {
                            *id = skeleton_cb_rd_int(r);
                        } else {
                            *id = skeleton_cb_rd_int16(r) as i32;
                        }
                        let mo = p32::<Morph>(s.morphs, (m as u32).wrapping_mul(0xc));
                        if version < 8 {
                            (*mo).num_keys = s.num_morph_frames as i16;
                        } else {
                            (*mo).num_keys = skeleton_cb_rd_int16(r);
                        }
                        (*mo)._unk08 = 1;
                        (*mo).keys = to32(skeleton_cb_new_vec_keys((*mo).num_keys as i32));
                        skeleton_mem_used = skeleton_mem_used.wrapping_add(((*mo).num_keys as i32).wrapping_mul(16));
                        let mut j: i16 = 0;
                        while j < (*mo).num_keys {
                            let key = p32::<VecKey>((*mo).keys, ((j as i32) as u32).wrapping_mul(0x10));
                            if version >= 8 {
                                (*key).time = skeleton_cb_rd_int16(r);
                            } else {
                                (*key).time = j;
                            }
                            (*key).v.x = skeleton_cb_rd_float(r);
                            (*key).v.y = skeleton_cb_rd_float(r);
                            (*key).v.z = skeleton_cb_rd_float(r);
                            j = j.wrapping_add(1);
                        }
                        m += 1;
                    }
                }
            }
        }

        skeleton_mem_used = skeleton_mem_used.wrapping_add(size_of::<Skeleton>() as i32);
        if skeleton_mem_used > skeleton_mem_peak {
            skeleton_mem_peak = skeleton_mem_used;
        }
        if skeleton_mem_limit >= 0 && skeleton_mem_used > skeleton_mem_limit {
            skeleton_cb_error_skeleton_memory();
        }
        true
    }

    // 0x544a10
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_ca_init_globals() {
        count(16);
        skeleton_count = 0;
        skeleton_count_limit = -1;
        skeleton_mem_used = 0;
        skeleton_mem_peak = 0;
        skeleton_mem_limit = -1;
    }

    // 0x544a40
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_ca_close_globals() {
        count(17);
    }

    unsafe fn read_tag_record(r: *mut Reader, key: *mut PosKey) -> i32 {
        count(18);
        (*key).time = skeleton_cb_rd_int(r);
        skeleton_cb_rd_vector(r, addr_of_mut!((*key).pos));
        skeleton_cb_rd_vector(r, addr_of_mut!((*key).inn));
        skeleton_cb_rd_vector(r, addr_of_mut!((*key).out));
        skeleton_cb_rd_error(r)
    }
    // 0x544a50
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_read_tag_record(r: *mut Reader, key: *mut PosKey) -> i32 {
        read_tag_record(r, key)
    }

    unsafe fn read_tag_records(r: *mut Reader, keys: *mut PosKey, n: u32) -> i32 {
        count(19);
        let mut i = 0u32;
        while i < n {
            let err = read_tag_record(r, keys.wrapping_add(i as usize));
            if err != 0 {
                return err;
            }
            i += 1;
        }
        0
    }
    // 0x544a90
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_read_tag_records(r: *mut Reader, keys: *mut PosKey, n: u32) -> i32 {
        read_tag_records(r, keys, n)
    }

    // ==== character.cpp =====================================================================================================

    // 0x540910
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_vw_add(w: *mut VertexWeights, bone: u8, weight: u8) {
        count(20);
        for i in 0..4 {
            if (*w).bones[i] == 0 {
                (*w).bones[i] = bone;
                (*w).weights[i] = weight;
                return;
            }
        }
    }

    // 0x540940
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_vw_clear_b(w: *mut VertexWeights, _a: i32, _b: i32) {
        count(21);
        (*w).bones = [0; 4];
    }

    // 0x540b80
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_free_skeletons(c: *mut Character) {
        count(22);
        if (*c).flags & CA_IN_MEMPOOL == 0 {
            let mut i = 0i32;
            while i < (*c).num_anims {
                skeleton_cb_delete_skeleton(*skel_slot(c, i));
                i += 1;
            }
        }
        (*c).num_anims = 0;
    }

    // 0x540bd0
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_free_skeleton(c: *mut Character, index: i32) {
        count(23);
        if (*c).flags & CA_IN_MEMPOOL == 0 {
            skeleton_cb_delete_skeleton(*skel_slot(c, index));
        }
        *skel_slot(c, index) = null_mut();
        if index == (*c).num_anims.wrapping_sub(1) {
            (*c).num_anims -= 1;
        }
    }

    // 0x540c10
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_lock_skeleton_count(c: *mut Character) {
        count(24);
        if (*c).flags & CA_SKELETONS_LOCKED == 0 {
            (*c).flags |= CA_SKELETONS_LOCKED;
            (*c).saved_num_anims = (*c).num_anims;
        }
    }

    // 0x540c30
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_unlock_skeleton_count(c: *mut Character) {
        count(25);
        if (*c).flags & CA_SKELETONS_LOCKED != 0 {
            let mut i = (*c).saved_num_anims;
            while i < (*c).num_anims {
                if (*c).flags & CA_IN_MEMPOOL == 0 {
                    skeleton_cb_delete_skeleton(*skel_slot(c, i));
                }
                *skel_slot(c, i) = null_mut();
                i += 1;
            }
            (*c).num_anims = (*c).saved_num_anims;
            (*c).flags &= !CA_SKELETONS_LOCKED;
        }
    }

    unsafe fn add_skeleton_trigger(c: *mut Character, anim: i32, name: *const c_char, frame: f32) {
        count(26);
        let s = *skel_slot(c, anim);
        let mut i = 0usize;
        while i < 5 {
            if (*s).triggers[i].name == 0 {
                break;
            }
            i += 1;
        }
        if i == 5 {
            return;
        }
        (*s).triggers[i].name = to32(skeleton_cb_add_unique(name));
        (*s).triggers[i].time = trigger_ticks(frame);
    }
    // 0x540c80
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_add_skeleton_trigger(c: *mut Character, anim: i32, name: *const c_char, frame: f32) {
        add_skeleton_trigger(c, anim, name, frame)
    }

    // 0x540cf0
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_ensure_skeleton_trigger(c: *mut Character, anim: i32, name: *const c_char,
                                                                 frame: f32) {
        count(27);
        let s = *skel_slot(c, anim);
        let mut i = 0usize;
        while i < 5 {
            let n = (*s).triggers[i].name;
            if n != 0 && strcmp(n as usize as *const u8, name as *const u8) == 0 {
                break;
            }
            i += 1;
        }
        if i == 5 {
            add_skeleton_trigger(c, anim, name, frame);
        }
    }

    // 0x540d70: the original's inverted test is kept (the slots whose name differs get the time).
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_set_skeleton_trigger_time(c: *mut Character, anim: i32, name: *const c_char,
                                                                   frame: f32) {
        count(28);
        let s = *skel_slot(c, anim);
        for i in 0..5 {
            let n = (*s).triggers[i].name;
            if n != 0 && strcmp(n as usize as *const u8, name as *const u8) != 0 {
                (*s).triggers[i].time = trigger_ticks(frame);
            }
        }
    }

    unsafe fn load_shadow(c: *mut Character, name: *const c_char, m: *mut Mesh) -> bool {
        count(29);
        (*m).shadow = null_mut();
        (*m).vim = skeleton_cb_vim_load(name, -1);
        (*m).skin = ((*m).vim as *mut u8).wrapping_add(offset_of!(Vim, skin)) as *mut Skin;
        let index = skeleton_cb_charinfo_find_by_name((*c).name.as_ptr() as *const c_char);
        if index >= 0 && skeleton_cb_charinfo_flags(index) & 1 == 0 {
            let mut buf = [0u8; 0x100];
            skeleton_cb_file_strip_ext(buf.as_mut_ptr() as *mut c_char, name);
            strcat(buf.as_mut_ptr(), b"_shadow.vim\0".as_ptr());
            skeleton_cb_print_attempt(buf.as_ptr() as *const c_char);
            (*m).shadow = skeleton_cb_vim_load(buf.as_ptr() as *const c_char, -1);
            skeleton_cb_print_shadow(!(*m).shadow.is_null() as i32);
        }
        (*c).flags |= CA_MESH_LOADED;
        true
    }
    // 0x540df0
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_load_shadow(c: *mut Character, name: *const c_char, m: *mut Mesh) -> bool {
        load_shadow(c, name, m)
    }

    // 0x540ed0
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_find_state_skeleton(c: *mut Character, name: *const c_char) -> i32 {
        count(30);
        let mut i = 0i32;
        while i < (*c).num_anims {
            let s = *skel_slot(c, i);
            if (*s).is_state == 1 && _stricmp(name, (*s).name as usize as *const c_char) == 0 {
                return i;
            }
            i += 1;
        }
        -1
    }

    // 0x540f20
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_find_action_skeleton(c: *mut Character, name: *const c_char) -> i32 {
        count(31);
        let mut i = 0i32;
        while i < (*c).num_anims {
            let s = *skel_slot(c, i);
            if (*s).is_state == 0 && _stricmp(name, (*s).name as usize as *const c_char) == 0 {
                return i;
            }
            i += 1;
        }
        -1
    }

    // 0x540f70
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_find_mesh_tag(c: *mut Character, name: *const c_char) -> i32 {
        count(32);
        let mut i = 0i32;
        while i < (*(*(*c).mesh).skin).num_bones {
            let skin = (*(*c).mesh).skin;
            if _stricmp(name, p32::<c_char>((*skin).bones, (i as u32).wrapping_mul(0xa0))) == 0 {
                return i;
            }
            i += 1;
        }
        i = 0;
        while i < (*(*(*c).mesh).skin).num_ext {
            let skin = (*(*c).mesh).skin;
            let e = *p32::<u32>((*skin).ext, (i as u32).wrapping_mul(0x38));
            if _stricmp(name, e as usize as *const c_char) == 0 {
                return (*skin).num_bones.wrapping_add(i);
            }
            i += 1;
        }
        -1
    }

    // 0x541020: the sizes are the 64-bit build's (sizeof(skeleton *) is 8).
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_report_memory(c: *mut Character) -> i32 {
        count(33);
        skeleton_cb_mem_indent();
        skeleton_cb_mem_line_empty((*c).name.as_ptr() as *const c_char);
        skeleton_cb_mem_indent();
        let bones = (*(*(*c).mesh).skin).num_bones.wrapping_mul(0xa0);
        skeleton_cb_mem_line_int(cs(b"bones :\0"), bones);
        skeleton_cb_mem_line_int(cs(b"bone weights :\0"), 0);
        let skin = (*(*c).mesh).skin;
        let mut tags = (*skin).num_ext.wrapping_mul(0x38);
        let mut i = 0i32;
        while i < (*skin).num_ext {
            let e = *p32::<u32>((*skin).ext, (i as u32).wrapping_mul(0x38));
            if e != 0 {
                tags = tags.wrapping_add(strlen(e as usize as *const u8) as i32);
            }
            i += 1;
        }
        skeleton_cb_mem_line_int(cs(b"tags :\0"), tags);
        let mut skel = (*c).num_anims.wrapping_mul((size_of::<Skeleton>() + size_of::<*mut Skeleton>()) as i32);
        for k in 0..100 {
            let s = (*c).skeletons[k];
            if !s.is_null() {
                skel = skel.wrapping_add(
                    (*s).num_pos_keys.wrapping_mul(64).wrapping_add((*s).num_rot_keys.wrapping_mul(36))
                        .wrapping_add((*s).num_bones.wrapping_mul(45)));
            }
        }
        skeleton_cb_mem_line_int(cs(b"skeleton :\0"), skel);
        skeleton_cb_mem_unindent();
        let total = skel.wrapping_add(tags).wrapping_add(bones);
        skeleton_cb_mem_line_int(cs(b"TOTAL :\0"), total);
        skeleton_cb_mem_unindent();
        total
    }

    // 0x541160
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_reload_mesh(c: *mut Character, lod: i32) {
        count(34);
        if lod < 0 || lod >= 2 {
            return;
        }
        let cur = get_lod_index(c);
        let want = *lod_slot(c, lod);
        if cur == lod || want.is_null() || (*c).mesh == want || (*c).pool.is_null() {
            return;
        }
        if cur < 0 {
            count(E_LOD_RANGE);
        }
        (*c).mesh = *lod_slot(c, lod);
        vim_save_bitmaps((**lod_slot(c, cur)).vim);
        let p = (*c).pool;
        (**lod_slot(c, cur)).vim = null_mut();
        skeleton_cb_mempool_reset(p);
        skeleton_cb_set_current_mempool((*c).pool);
        let l = *lod_slot(c, lod);
        load_shadow(c, addr_of_mut!((*l).filename) as *const c_char, l);
        vim_restore_bitmaps((**lod_slot(c, lod)).vim);
        if !(**lod_slot(c, lod)).shadow.is_null() {
            vim_restore_bitmaps((**lod_slot(c, lod)).shadow);
        }
        skeleton_cb_set_current_mempool(null_mut());
    }

    // 0x541240
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_replace_texture(c: *mut Character, index: i32, file: *const c_char) {
        count(35);
        skeleton_cb_bm_replace_file(*texture_slot((*(*c).mesh).vim, index), file, -1);
    }

    unsafe fn get_lod_index(c: *mut Character) -> i32 {
        count(36);
        for i in 0..2 {
            if (*c).mesh == (*c).lods[i] {
                return i as i32;
            }
        }
        -1
    }
    // 0x541270
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_get_lod_index(c: *mut Character) -> i32 {
        get_lod_index(c)
    }

    // 0x541290
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_ca_init(pool_size: i32) {
        count(37);
        ca_num_characters = 0;
        ca_num_characters_limit = -1;
        ca_mem_used = 0;
        ca_mem_peak = 0;
        ca_mem_limit = -1;
        let n = if pool_size == -1 { 0x1400 } else { pool_size };
        skeleton_cb_pool_allocate(n);
        for i in 0..CA_MAX_MESHES {
            (*mesh_slot(i)).owner = null_mut();
        }
        for i in 0..CA_MAX_CHARACTERS {
            character_clear(character(i));
        }
    }

    unsafe fn character_clear(c: *mut Character) {
        count(38);
        (*c).name[0] = 0;
        (*c).num_anims = 0;
        (*c)._unk050 = 0;
        (*c).lods = [null_mut(); 2];
        (*c)._unk1f0 = 0;
        (*c).flags = 0;
    }
    // 0x541300
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_character_clear(c: *mut Character) {
        character_clear(c)
    }

    // 0x541330
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_ca_close() {
        count(39);
        for i in 0..CA_MAX_CHARACTERS {
            if (*character(i)).flags & CA_LOADED != 0 {
                character_unload(character(i));
            }
        }
        skeleton_cb_pool_release();
    }

    unsafe fn character_unload(c: *mut Character) {
        count(40);
        ca_num_characters = ca_num_characters.wrapping_sub(1);
        if (*c).flags & CA_IN_MEMPOOL == 0 {
            let mut i = 0i32;
            while i < (*c).num_anims {
                skeleton_cb_delete_skeleton(*skel_slot(c, i));
                i += 1;
            }
            for k in 0..2 {
                let m = (*c).lods[k];
                if !m.is_null() && !(*m).vim.is_null() {
                    rs_skeleton_vim_free((*m).vim);
                    (*m).vim = null_mut();
                }
            }
        }
        for k in 0..2 {
            if !(*c).lods[k].is_null() {
                (*(*c).lods[k]).owner = null_mut();
            }
        }
        (*c).name[0] = 0;
        character_clear(c);
    }
    // 0x541360
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_character_unload(c: *mut Character) {
        character_unload(c)
    }

    unsafe fn ca_find_character(name: *const c_char) -> *mut Character {
        count(41);
        for i in 0..CA_MAX_CHARACTERS {
            if _stricmp(name, (*character(i)).name.as_ptr() as *const c_char) == 0 {
                return character(i);
            }
        }
        null_mut()
    }
    // 0x541400
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_ca_find_character(name: *const c_char) -> *mut Character {
        ca_find_character(name)
    }

    // 0x541450
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_character_load(names: *const *const c_char, num_names: i32, keep_loaded: bool,
                                                        _unused: i32, model_pool: *mut c_void,
                                                        char_pool: *mut c_void) -> *mut Character {
        count(42);
        let mut c = ca_find_character(*names);
        if c.is_null() {
            c = character_create_base(names, num_names, model_pool, char_pool);
            if c.is_null() {
                skeleton_cb_error_cannot_load(*names);
            }
        } else if vim_bitmaps_loaded((*(*c).mesh).vim) == 0 {
            skeleton_cb_print_reloading(*names);
            skeleton_cb_vim_reload_bitmaps(*names, (*(*c).mesh).vim);
        }
        if keep_loaded {
            (*c).flags |= CA_KEEP_LOADED;
        }
        c
    }

    unsafe fn character_create_base(names: *const *const c_char, num_names: i32, model_pool: *mut c_void,
                                    char_pool: *mut c_void) -> *mut Character {
        count(43);
        let mut buf = [0u8; 0x100];
        let mut i = 0usize;
        while i < CA_MAX_CHARACTERS {
            if (*character(i)).flags & CA_LOADED == 0 {
                break;
            }
            i += 1;
        }
        if i == CA_MAX_CHARACTERS {
            skeleton_cb_error_no_character_room(*names);
        }
        let c = character(i);
        character_clear(c);
        (*c).flags |= CA_LOADED;
        ca_num_characters = ca_num_characters.wrapping_add(1);
        skeleton_cb_file_strip_ext(buf.as_mut_ptr() as *mut c_char, *names);
        strcpy((*c).name.as_mut_ptr(), buf.as_ptr());

        let m = ca_preload_alloc_slot();
        if m.is_null() {
            count(E_SLOT_FULL);
        }
        (*c).lods[0] = m;
        (*m).owner = c;
        (*c).mesh = m;
        if !model_pool.is_null() {
            skeleton_cb_set_current_mempool(model_pool);
            (*c).pool = model_pool;
        } else {
            (*c).pool = null_mut();
        }
        load_shadow(c, (*c).name.as_ptr() as *const c_char, (*c).lods[0]);
        strcpy(addr_of_mut!((*(*c).lods[0]).filename) as *mut u8, (*c).name.as_ptr());
        if !model_pool.is_null() {
            skeleton_cb_set_current_mempool(null_mut());
            if !char_pool.is_null() {
                skeleton_cb_set_current_mempool(char_pool);
            }
        }

        let mut k = 1i32;
        while k < num_names {
            let nm = *names.wrapping_offset(k as isize);
            if !nm.is_null() {
                skeleton_cb_file_strip_ext(buf.as_mut_ptr() as *mut c_char, nm);
                let m = ca_preload_alloc_slot();
                if m.is_null() {
                    count(E_SLOT_FULL);
                }
                strcpy(addr_of_mut!((*m).filename) as *mut u8, buf.as_ptr());
                if k >= 2 {
                    count(E_LOD_RANGE);
                }
                *lod_slot(c, k) = m;
                (*m).owner = c;
            }
            k += 1;
        }
        if skeleton_cb_is_mempool_active() != 0 {
            (*c).flags |= CA_IN_MEMPOOL;
        }
        c
    }
    // 0x541500
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_character_create_base(names: *const *const c_char, num_names: i32,
                                                               model_pool: *mut c_void,
                                                               char_pool: *mut c_void) -> *mut Character {
        character_create_base(names, num_names, model_pool, char_pool)
    }

    unsafe fn ca_preload_alloc_slot() -> *mut Mesh {
        count(44);
        for i in 0..CA_MAX_MESHES {
            let m = mesh_slot(i);
            if (*m).owner.is_null() {
                (*m).vim = null_mut();
                return m;
            }
        }
        null_mut()
    }
    // 0x541700
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_ca_preload_alloc_slot() -> *mut Mesh {
        ca_preload_alloc_slot()
    }

    unsafe fn character_release(c: *mut Character) {
        count(45);
        character_unload(c);
        (*c).flags &= !CA_LOADED;
    }
    // 0x541740
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_character_release(c: *mut Character) {
        character_release(c)
    }

    // 0x541760
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_character_release_all() {
        count(46);
        for i in 0..CA_MAX_CHARACTERS {
            let f = (*character(i)).flags;
            if f & CA_LOADED != 0 && (*character(i)).flags & CA_KEEP_LOADED == 0 {
                character_release(character(i));
            }
        }
    }

    // 0x5418f0: the entry names through the header at the start of ca_preload_data.
    #[no_mangle]
    pub unsafe extern "C" fn rs_skeleton_ca_preload_find(name: *const c_char, offset: *mut i32, size: *mut i32) -> i32 {
        count(47);
        if ca_preload_loaded != 0 {
            let n = ca_preload_count;
            if n > 70 {
                count(E_PRELOAD_RANGE);
            }
            let mut e = (addr_of_mut!(ca_preload_data) as *mut u8).wrapping_add(0x10);
            let offs = addr_of_mut!(ca_preload_tbl.offsets) as *mut i32;
            let sizes = addr_of_mut!(ca_preload_tbl.sizes) as *mut i32;
            let mut i = 0i32;
            while i < n {
                if _stricmp(name, e as *const c_char) == 0 {
                    *offset = *offs.wrapping_offset(i as isize);
                    *size = *sizes.wrapping_offset(i as isize);
                    return 1;
                }
                e = e.wrapping_add(0x48);
                i += 1;
            }
        }
        0
    }

}

#[cfg(test)]
mod tests {
    use super::maths::*;

    #[test]
    fn root_velocity_constants() {
        // 4800 ticks = 30 frames = one second: the scale is 1.
        let t = ticks_to_frames(4800, 0);
        assert_eq!(t, 30.0);
        assert_eq!(per_second(t), 1.0);
        // The double-folded 1/160 differs from the float one for some tick counts.
        let float_way = |n: i32| n as f32 * (1.0f32 / 160.0);
        let differ = (0..200000).filter(|&n| ticks_to_frames(n, 0).to_bits() != float_way(n).to_bits()).count();
        assert!(differ > 0);
    }

    #[test]
    fn trigger_ticks_and_align() {
        assert_eq!(trigger_ticks(1.0), 160);
        assert_eq!(trigger_ticks(0.0), 0);
        assert_eq!(trigger_ticks(-2.0), -320);
        // Sum.exe: the float constant, every product on the x87 stack (53 bits). Equal at every whole frame (D27670).
        let sum_exe = |n: i32| (n as f64 * TRIGGER_THIRTIETH * 30.0 * 160.0) as i32;
        assert_eq!((0..=3000).filter(|&n| trigger_ticks(n as f32) != sum_exe(n)).count(), 0);
        assert_eq!(trigger_ticks(63.0), 10080);
        assert_eq!(align16(0), 0);
        assert_eq!(align16(1), 16);
        assert_eq!(align16(16), 16);
        assert_eq!(align16(17), 32);
        // C's % on a negative: -1 % 16 = -1, so -1 + 17 = 16.
        assert_eq!(align16(-1), 16);
    }

    #[test]
    fn key_conversions() {
        assert_eq!(scaled(1.0, 16383.0) as i16, 16383);
        assert_eq!(scaled(-0.5, 2.54) as i8, -1);
        // 2.54f widened is 2.5399999618..., so 100 * 2.54f is 253.99999..., truncated 253, as a byte -3 (not 254 / -2).
        assert_eq!(scaled(100.0, 2.54) as i8, -3);
        assert_eq!(scaled(f32::NAN, 127.0), i32::MIN);
        assert!(tiny(0.00009) && !tiny(0.0001) && tiny(-0.00005));
    }
}
