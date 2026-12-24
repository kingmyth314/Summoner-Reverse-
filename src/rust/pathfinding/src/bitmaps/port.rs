//! The functions of the module bitmaps that work on the game's data (bitmaps.rs: the rules and the pure helpers).
use super::*;
use crate::glue::cvtt;
use core::ffi::c_void;
use core::mem::{offset_of, size_of};
use core::ptr::{addr_of, addr_of_mut, null, null_mut};

pub type File = u8;

/// bitmap_entry (bmpman.h), the 64-bit layout.
#[repr(C)]
pub struct Entry {
    pub name: *const u8,
    pub name_checksum: i32,
    pub width: u16,
    pub height: u16,
    pub num_pixels: i32,
    pub ty: i32,
    pub anim_type: i32,
    pub format: i32,
    pub num_levels: u8,
    pub num_frames: u8,
    pub _pad1e: [u8; 2],
    pub data: *mut u8,
    pub frames_per_ms: f32,
    pub palette: *mut u8,
    pub next: *mut Entry,
    pub prev: *mut Entry,
    pub lock_count: u8,
    pub _pad35: [u8; 3],
    pub total_bytes: i32,
    pub path_id: i32,
    pub reduced: u8,
    pub _pad41: [u8; 3],
    pub mark_count: i32,
}
const _: () = assert!(size_of::<Entry>() == 104 && offset_of!(Entry, width) == 12 && offset_of!(Entry, ty) == 20
    && offset_of!(Entry, num_levels) == 32 && offset_of!(Entry, data) == 40 && offset_of!(Entry, frames_per_ms) == 48
    && offset_of!(Entry, palette) == 56 && offset_of!(Entry, next) == 64 && offset_of!(Entry, prev) == 72
    && offset_of!(Entry, lock_count) == 80 && offset_of!(Entry, total_bytes) == 84 && offset_of!(Entry, path_id) == 88
    && offset_of!(Entry, reduced) == 92 && offset_of!(Entry, mark_count) == 96);

const MAX_BITMAPS: usize = 0xaf0;
const HASH_SIZE: i32 = 0xaf1;
const PATH_ANY: i32 = 9999999;
const PALETTE_BYTES: i32 = 0x300;

extern "C" {
    // bmpman.cpp's data
    static mut Load_mipmaps: u8;
    static mut bm_hash_table: [*mut Entry; HASH_SIZE as usize];
    static mut bm_hash_table_mark: [*mut Entry; HASH_SIZE as usize];
    static mut bm_name_pool: [u8; 0x10000];
    static mut bm_bitmaps: [Entry; MAX_BITMAPS];
    static mut bm_used_list: Entry;
    static mut bm_free_list: Entry;
    static mut bm_mark_name_pool_length: i32;
    static mut bm_missing_bitmap_pixels: [u8; 32 * 32 * 3];
    static mut bm_missing_created: u8;
    static mut bm_reduce_textures: u8;
    static mut bm_inited: u8;
    static mut bm_mark_active: i32;
    static mut bm_preload_on_load: i32;
    // targautils.cpp's
    static mut tga_last_path_id: i32;
    // other units'
    static milliseconds_unpaused: i32;
    static calling_a_command_function: i32;
    static doing_help_for_comand: i32;
    static checking_status_for_command: i32;
    static arg_type: u32;
    static mut string_buffer: [u8; 256];

    // the CRT
    fn tolower(c: i32) -> i32;
    fn _stricmp(a: *const u8, b: *const u8) -> i32;

    // File (recorded and replayed in --rust-check)
    #[cfg_attr(feature = "retired_bitmaps", link_name = "rs_vfile_File_open")] fn bitmaps_f_open(f: *mut File, name: *const u8, mode: i32, path_id: i32) -> i32;
    #[cfg_attr(feature = "retired_bitmaps", link_name = "rs_vfile_File_close")] fn bitmaps_f_close(f: *mut File) -> i32;
    #[cfg_attr(feature = "retired_bitmaps", link_name = "rs_vfile_File_error")] fn bitmaps_f_error(f: *mut File) -> i32;
    #[cfg_attr(feature = "retired_bitmaps", link_name = "rs_vfile_File_seek")] fn bitmaps_f_seek(f: *mut File, pos: i32, origin: i32) -> i32;
    fn bitmaps_f_size(f: *mut File) -> i32;
    #[cfg_attr(feature = "retired_bitmaps", link_name = "rs_vfile_File_tell")] fn bitmaps_f_tell(f: *mut File) -> i32;
    fn bitmaps_f_read(f: *mut File, buf: *mut u8, len: i32) -> i32;
    fn bitmaps_f_read_int(f: *mut File) -> i32;
    fn bitmaps_f_read_int16(f: *mut File) -> i16;
    fn bitmaps_f_read_int8(f: *mut File) -> i8;
    fn bitmaps_f_read_uint8(f: *mut File) -> u8;
    fn bitmaps_f_path_id(f: *mut File) -> i32;
    fn bitmaps_f_exists(name: *const u8, path_id: i32) -> i32;
    // the heap
    fn bitmaps_h_new(size: usize) -> *mut u8;
    #[cfg_attr(feature = "retired_bitmaps", link_name = "rs_allocators_delete_array")] fn bitmaps_h_delete(p: *mut u8);
    // the world
    #[cfg_attr(feature = "retired_bitmaps", link_name = "rs_gr2d_mark_texture_dirty")] fn bitmaps_w_gr_mark_texture_dirty(bm: i32);
    #[cfg_attr(feature = "retired_bitmaps", link_name = "rs_gr2d_tcache_free")] fn bitmaps_w_gr_tcache_free(bm: i32);
    #[cfg_attr(feature = "retired_bitmaps", link_name = "rs_gr2d_page_in")] fn bitmaps_w_gr_page_in(bm: i32, flags: i32);
    #[cfg_attr(feature = "retired_bitmaps", link_name = "_Z24exp_bm_entries_allocatedii")] fn bitmaps_w_exp_bm_entries_allocated(index: i32, count: i32);
    fn bitmaps_w_exp_bm_loaded(index: i32, count: i32, filename: *const u8, w: i32, h: i32, reduced: i32);
    #[cfg_attr(feature = "retired_bitmaps", link_name = "rs_console_saves_process_command")] fn bitmaps_w_process_command(types: i32);
    #[cfg_attr(feature = "retired_bitmaps", link_name = "rs_engine_misc_print_to_console")] fn bitmaps_w_print_to_console(s: *const u8, flags: i32);
    // made live in every mode
    fn bitmaps_r_exp_bm_nominal_size(index: i32, w: *mut i32, h: *mut i32) -> i32;
    fn bitmaps_r_names_add(s: *const u8) -> *const u8;
    fn bitmaps_r_names_get_length() -> i32;
    fn bitmaps_r_names_set_length(n: u32);
    fn bitmaps_r_names_reset();
    #[cfg_attr(feature = "retired_bitmaps", link_name = "rs_vfile_file_change_ext")] fn bitmaps_r_file_change_ext(out: *mut u8, name: *const u8, ext: *const u8);
    /// VSDK_ERROR: never returns. `unit` 0 = bmpman.cpp, 1 = targautils.cpp.
    fn bitmaps_r_error(unit: i32, line: i32, msg: *const u8) -> !;
    // the frames that own a File: back into this file with it
    fn bitmaps_fr_read_vbm_header(name: *const u8, w: *mut i32, h: *mut i32, format: *mut i32, num_frames: *mut i32,
                                  num_levels: *mut i32, fps: *mut i32, path_id: i32);
    fn bitmaps_fr_lock_vbm(index: i32);
    fn bitmaps_fr_tga_read_header(name: *const u8, w: *mut i32, h: *mut i32, bpp: *mut i32, path_id: i32) -> i32;
    fn bitmaps_fr_tga_read_bitmap(name: *const u8, data: *mut u8, palette: *mut u8, path_id: i32) -> i32;
    fn bitmaps_fr_pcx_read_header(name: *const u8, w: *mut i32, h: *mut i32, bpp: *mut i32, palette: *mut u8, path_id: i32) -> i32;
    fn bitmaps_fr_pcx_read_bitmap(name: *const u8, data: *mut u8, palette: *mut u8, path_id: i32) -> i32;
    fn bitmaps_fr_m2v_read_header(name: *const u8, w: *mut i32, h: *mut i32) -> i32;
    fn bitmaps_fr_m2v_read_bitmap(name: *const u8, data: *mut *mut u8) -> i32;
}

#[inline(always)]
unsafe fn ent(index: i32) -> *mut Entry {
    (addr_of_mut!(bm_bitmaps) as *mut Entry).wrapping_offset(index as isize)
}
#[inline(always)]
unsafe fn index_of(e: *const Entry) -> i32 {
    ((e as isize).wrapping_sub(addr_of!(bm_bitmaps) as isize) / size_of::<Entry>() as isize) as i32
}
unsafe fn slot(i: i32) -> *mut *mut Entry {
    (addr_of_mut!(bm_hash_table) as *mut *mut Entry).wrapping_offset((i % HASH_SIZE) as isize)
}
#[inline(always)]
unsafe fn used() -> *mut Entry {
    addr_of_mut!(bm_used_list)
}
#[inline(always)]
unsafe fn free() -> *mut Entry {
    addr_of_mut!(bm_free_list)
}
unsafe fn list_init(l: *mut Entry) {
    (*l).next = l;
    (*l).prev = l;
}
unsafe fn list_append(l: *mut Entry, e: *mut Entry) {
    let last = (*l).prev;
    (*last).next = e;
    (*l).prev = e;
    (*e).next = l;
    (*e).prev = last;
}
unsafe fn list_remove(e: *mut Entry) {
    (*(*e).prev).next = (*e).next;
    (*(*e).next).prev = (*e).prev;
}

// ---- The console commands -------------------------------------------------------------------------------------------
const ARG_NONE: i32 = 1;
const ARG_TRUE: i32 = 0x40;
const ARG_FALSE: i32 = 0x80;

unsafe fn console_text(t: &Text<256>) {
    let out = addr_of_mut!(string_buffer) as *mut u8;
    copy_nonoverlapping(t.ptr(), out, t.len() + 1);
    bitmaps_w_print_to_console(out, 0);
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_cmd_load_mipmaps() {
    count(C_CMD_LOAD_MIPMAPS);
    if calling_a_command_function != 0 {
        bitmaps_w_process_command(ARG_TRUE | ARG_FALSE | ARG_NONE); console_stop!();
        let t = addr_of!(arg_type).read_volatile() as i32;
        if t & ARG_TRUE != 0 {
            Load_mipmaps = 1;
        } else if t & ARG_FALSE != 0 {
            Load_mipmaps = 0;
        } else if t & ARG_NONE != 0 {
            Load_mipmaps ^= 1;
        }
    }
    if doing_help_for_comand != 0 {
        let mut s = Text::<256>::new();
        s.lit(b"Usage: load_mipmaps [bool]\nSets Load_mipmaps to true or false. If nothing passed, then toggles it\n");
        console_text(&s);
    }
    if checking_status_for_command != 0 {
        let mut s = Text::<256>::new();
        s.lit(b"load_mipmaps is ").lit(if Load_mipmaps != 0 { b"TRUE" } else { b"FALSE" }).lit(b"\n");
        console_text(&s);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_cmd_change_texture_res() {
    count(C_CMD_CHANGE_TEXTURE_RES);
    rs_bitmaps_set_reduce_textures(bm_reduce_textures == 0);
    let mut s = Text::<256>::new();
    s.lit(b"Low resolution textures are now ").lit(if bm_reduce_textures != 0 { b"enabled" } else { b"disabled" }).lit(b"!\n");
    bitmaps_w_print_to_console(s.ptr(), 0);
}

// ---- The small exports over the pure helpers ------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_calc_num_pixels(w: i32, h: i32, num_levels: i32) -> i32 {
    count(C_CALC_NUM_PIXELS);
    calc_num_pixels(w, h, num_levels)
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_bytes_per_pixel(format: i32) -> i32 {
    count(C_BYTES_PER_PIXEL);
    bytes_per_pixel(format)
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_bits_per_pixel(format: i32) -> i32 {
    count(C_BITS_PER_PIXEL);
    rs_bitmaps_bytes_per_pixel(format).wrapping_mul(8)
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_is_valid_size(w: i32, h: i32) -> bool {
    count(C_IS_VALID_SIZE);
    is_valid_size(w, h)
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_imin(a: i32, b: i32) -> i32 {
    count(C_IMIN);
    if a < b { a } else { b }
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_tga_rle_encode_row(dst: *mut u8, src: *mut u8, dst_bpp: i32, src_bpp: i32, row_bytes: i32) -> i32 {
    tga_rle_encode_row(dst, src, dst_bpp, src_bpp, row_bytes)
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_tga_convert_pixels(dst: *mut u8, src: *mut u8, n: i32, src_bpp: i32, dst_bpp: i32) -> i32 {
    tga_convert_pixels(dst, src, n, src_bpp, dst_bpp)
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_bytes_equal(a: *const u8, b: *const u8, n: i32) -> i32 {
    bytes_equal(a, b, n) as i32
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_tga_rle_decode(dst: *mut u8, src: *mut u8, num_pixels: i32, pixel_size: i32) -> i32 {
    tga_rle_decode(dst, src, num_pixels, pixel_size)
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_copy_pixels_advance(n: i32, dst: *mut *mut u8, src: *mut *mut u8, size: i32) {
    copy_pixels_advance(n, dst, src, size)
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_image_error_string(n: i32) -> *const u8 {
    image_error_string(n)
}

// ---- The names and the hash table -----------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_hash_name(name: *const u8) -> i32 {
    count(C_HASH_NAME);
    if name.is_null() {
        return -1;
    }
    hash_name(name, |c| tolower(c))
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_hash_insert(e: *mut Entry) {
    count(C_HASH_INSERT);
    let mut i = (*e).name_checksum;
    while !(*slot(i)).is_null() {
        i = i.wrapping_add(1);
    }
    *slot(i) = e;
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_find(name: *const u8) -> i32 {
    count(C_FIND);
    let hash = rs_bitmaps_hash_name(name);
    let mut i = hash;
    loop {
        let e = *slot(i);
        if e.is_null() {
            return -1;
        }
        if (*e).name_checksum == hash && _stricmp((*e).name, name) == 0 {
            return index_of(e);
        }
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_get_type_from_ext(name: *const u8) -> i32 {
    count(C_GET_TYPE_FROM_EXT);
    let Some(dot) = rfind_char(name, b'.') else {
        return TYPE_NONE;
    };
    let ext = name.add(dot + 1);
    for (text, ty) in [(b"pcx\0", TYPE_PCX), (b"tga\0", TYPE_TGA), (b"vbm\0", TYPE_VBM), (b"m2v\0", TYPE_M2V)] {
        if _stricmp(ext, text.as_ptr()) == 0 {
            return ty;
        }
    }
    TYPE_NONE
}

// ---- The marks, the lists --------------------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_set_mark() {
    count(C_SET_MARK);
    if bm_mark_active != 0 {
        bitmaps_r_error(0, 0x51d, b"bm_set_mark within bm_set_mark not allowed!\0".as_ptr());
    }
    bm_mark_active = 1;
    bm_mark_name_pool_length = bitmaps_r_names_get_length();
    let mut e = (*used()).next;
    while e != used() {
        (*e).mark_count = (*e).mark_count.wrapping_add(1);
        e = (*e).next;
    }
    copy_nonoverlapping(addr_of!(bm_hash_table), addr_of_mut!(bm_hash_table_mark), 1);
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_release_from_mark() {
    count(C_RELEASE_FROM_MARK);
    if bm_mark_active == 0 {
        bitmaps_r_error(0, 0x52f, b"bm_release_from_mark without bm_set_mark not allowed!\0".as_ptr());
    }
    bm_mark_active = 0;
    bitmaps_r_names_set_length(bm_mark_name_pool_length as u32);
    let mut first = (*used()).next;
    let mut e = first;
    while e != used() {
        let next = (*e).next;
        if (*e).mark_count > 0 {
            (*e).mark_count -= 1;
        } else {
            rs_bitmaps_release(index_of(e));
            first = (*used()).next;
        }
        e = next;
    }
    copy_nonoverlapping(addr_of!(bm_hash_table_mark), addr_of_mut!(bm_hash_table), 1);
    e = first;
    while e != used() {
        // The names past the restored length (bm_replace_file renames) are added again. A name outside the pool
        // ("USERBMAP", none) lies below it, as in the C++.
        if ((*e).name as isize).wrapping_sub(addr_of!(bm_name_pool) as isize) >= bm_mark_name_pool_length as isize {
            let mut name = Text::<256>::new();
            name.str((*e).name);
            (*e).name = bitmaps_r_names_add(name.ptr());
            rs_bitmaps_hash_insert(e);
        }
        e = (*e).next;
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_close() {
    count(C_CLOSE);
    while (*used()).next != used() {
        let bm = index_of((*used()).next);
        rs_bitmaps_free_data(bm, true);
        rs_bitmaps_release(bm);
    }
    bm_inited = 0;
    bitmaps_r_names_reset();
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_init() {
    count(C_INIT);
    if bm_inited != 0 {
        return;
    }
    list_init(free());
    list_init(used());
    for i in 0..MAX_BITMAPS as i32 {
        list_append(used(), ent(i));
    }
    (addr_of_mut!(bm_hash_table) as *mut *mut Entry).write_bytes(0, HASH_SIZE as usize);
    for i in 0..MAX_BITMAPS as i32 {
        rs_bitmaps_free_entry(i);
    }
    let mut p = addr_of_mut!(bm_missing_bitmap_pixels) as *mut u8;
    for y in 0..32 {
        for x in 0..32 {
            let c: [u8; 3] = if x & 7 != 0 && y & 7 != 0 { [0x8e, 0x79, 0x79] } else { [0x40; 3] };
            copy_nonoverlapping(c.as_ptr(), p, 3);
            p = p.add(3);
        }
    }
    bm_inited = 1;
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_free_entry(index: i32) {
    count(C_FREE_ENTRY);
    let e = ent(index);
    list_remove(e);
    list_append(free(), e);
    // anim_type, num_frames, frames_per_ms, path_id and reduced are left as they were
    (*e).name = null();
    (*e).name_checksum = -1;
    (*e).ty = TYPE_NONE;
    (*e).width = 0;
    (*e).height = 0;
    (*e).num_levels = 0;
    (*e).num_pixels = 0;
    (*e).format = FORMAT_NONE;
    (*e).data = null_mut();
    (*e).palette = null_mut();
    (*e).lock_count = 0;
    (*e).total_bytes = 0;
    (*e).mark_count = 0;
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_alloc_entry() -> *mut Entry {
    count(C_ALLOC_ENTRY);
    let e = (*free()).next;
    list_remove(e);
    let next = (*used()).next;
    (*used()).next = e;
    (*e).next = next;
    (*next).prev = e;
    (*e).prev = used();
    bitmaps_w_exp_bm_entries_allocated(index_of(e), 1);
    e
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_alloc_entries(n: i32) -> *mut Entry {
    count(C_ALLOC_ENTRIES);
    let mut run = 0;
    let mut start = 0;
    for i in 0..MAX_BITMAPS as i32 {
        if (*ent(i)).ty == TYPE_NONE {
            if run == 0 {
                start = i;
            }
            run += 1;
        } else {
            run = 0;
        }
        if run == n {
            for j in start..start + n {
                list_remove(ent(j));
                list_append(used(), ent(j));
            }
            bitmaps_w_exp_bm_entries_allocated(start, n);
            return ent(start);
        }
    }
    null_mut()
}
unsafe fn delete_pixels(e: *mut Entry) {
    if !(*e).data.is_null() {
        bitmaps_h_delete((*e).data);
        (*e).data = null_mut();
    }
    if !(*e).palette.is_null() {
        bitmaps_h_delete((*e).palette);
        (*e).palette = null_mut();
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_free_data(bm: i32, force: bool) {
    count(C_FREE_DATA);
    let mut e = ent(bm);
    if (*e).anim_type == ANIM_HEADER || (*e).anim_type == ANIM_FRAME {
        if (*e).anim_type == ANIM_FRAME {
            e = e.wrapping_sub((*e).num_frames as usize);
        }
        if !force {
            (*e).lock_count = (*e).lock_count.wrapping_sub(1);
            if (*e).lock_count != 0 {
                return;
            }
        }
        delete_pixels(e);
        for i in 1..=(*e).num_frames as usize {
            (*e.wrapping_add(i)).data = null_mut();
            (*e.wrapping_add(i)).palette = null_mut();
        }
    } else if (*e).ty != TYPE_USER {
        delete_pixels(e);
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_unlock(bm: i32) {
    count(C_UNLOCK);
    rs_bitmaps_free_data(bm, false);
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_release(bm: i32) {
    count(C_RELEASE);
    let e = ent(bm);
    if (*e).anim_type == ANIM_HEADER {
        let mut i = 0;
        while i < (*e).num_frames as i32 {
            bitmaps_w_gr_tcache_free(bm + 1 + i);
            i += 1;
        }
    } else {
        bitmaps_w_gr_tcache_free(bm);
    }
    rs_bitmaps_free_entry(bm);
}

// ---- The half-size textures ------------------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_set_reduce_textures(reduce: bool) {
    count(C_SET_REDUCE_TEXTURES);
    if (bm_reduce_textures != 0) == reduce {
        return;
    }
    bm_reduce_textures = reduce as u8;
    let mut e = (*used()).next;
    while e != used() {
        rs_bitmaps_set_reduced(index_of(e), reduce);
        e = (*e).next;
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_set_reduced(bm: i32, reduce: bool) {
    count(C_SET_REDUCED);
    let e = ent(bm);
    if reduce {
        if (*e).anim_type != ANIM_NONE || (*e).reduced != 0 || (*e).num_levels <= 1 || (*e).num_frames != 1 || (*e).lock_count != 0 {
            return;
        }
        (*e).reduced = 1;
        (*e).width >>= 1;
        (*e).height >>= 1;
        (*e).num_levels -= 1;
    } else {
        if (*e).reduced == 0 || (*e).lock_count != 0 {
            return;
        }
        (*e).reduced = 0;
        (*e).width <<= 1;
        (*e).height <<= 1;
        (*e).num_levels = (*e).num_levels.wrapping_add(1);
    }
    (*e).num_pixels = rs_bitmaps_calc_num_pixels((*e).width as i32, (*e).height as i32, (*e).num_levels as i32);
    bitmaps_w_gr_mark_texture_dirty(index_of(e)); // total_bytes is not updated (the original's)
}

// ---- The getters ------------------------------------------------------------------------------------------------------
// bm_handle_to_index, bm_get_current_frame, bm_get_dimensions and bm_get_num_frames run millions of times a run: they have
// no counter (the check build's glue counts its sampled calls).
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_handle_to_index(bm: i32) -> i32 {
    bm
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_get_current_frame(bm: i32) -> i32 {
    let e = ent(bm);
    if (*e).anim_type == ANIM_HEADER {
        let frame = cvtt(milliseconds_unpaused as u32 as f64 * (*e).frames_per_ms as f64);
        return (frame % (*e).num_frames as i32).wrapping_add(bm).wrapping_add(1);
    }
    bm
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_get_num_frames(bm: i32, anim_secs: *mut f32) -> i32 {
    let e = ent(bm);
    if (*e).anim_type == ANIM_HEADER {
        if !anim_secs.is_null() {
            *anim_secs = ((*e).num_frames as f64 / (*e).frames_per_ms as f64 * 0.001f32 as f64) as f32;
        }
        return (*e).num_frames as i32;
    }
    if !anim_secs.is_null() {
        *anim_secs = 1.0;
    }
    1
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_get_dimensions(bm: i32, w: *mut i32, h: *mut i32) {
    let i = rs_bitmaps_get_current_frame(bm);
    if i == -1 {
        *h = 0;
        *w = 0;
        return;
    }
    if bitmaps_r_exp_bm_nominal_size(i, w, h) != 0 {
        return;
    }
    *w = (*ent(i)).width as i32;
    *h = (*ent(i)).height as i32;
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_get_mipmap_info(bm: i32, w: *mut i32, h: *mut i32, num_pixels: *mut i32, num_levels: *mut i32) {
    count(C_GET_MIPMAP_INFO);
    let e = ent(rs_bitmaps_get_current_frame(bm));
    if (*e).ty == TYPE_NONE {
        *h = 0;
        *w = 0;
        return;
    }
    *w = (*e).width as i32;
    *h = (*e).height as i32;
    *num_pixels = (*e).num_pixels;
    *num_levels = (*e).num_levels as i32;
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_get_format(bm: i32) -> i32 {
    count(C_GET_FORMAT);
    (*ent(rs_bitmaps_get_current_frame(bm))).format
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_has_alpha(bm: i32) -> bool {
    count(C_HAS_ALPHA);
    if bm < 0 {
        return false;
    }
    let format = rs_bitmaps_get_format(bm);
    format == FORMAT_4444 || format == FORMAT_8888 || format == FORMAT_1555
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_get_data(bm: i32, data: *mut *mut u8, palette: *mut *mut u8) -> i32 {
    count(C_GET_DATA);
    let e = ent(rs_bitmaps_get_current_frame(bm));
    *data = (*e).data;
    *palette = (*e).palette;
    (*e).format
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_get_filename(bm: i32) -> *const u8 {
    count(C_GET_FILENAME);
    let mut e = ent(bm);
    if (*e).anim_type == ANIM_FRAME {
        e = e.wrapping_sub((*e).num_frames as usize);
    }
    (*e).name
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_set_preload_on_load(on: i32) {
    count(C_SET_PRELOAD_ON_LOAD);
    bm_preload_on_load = on;
}

// ---- Loading a bitmap's header ----------------------------------------------------------------------------------------
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_read_vbm_header(f: *mut File, name: *const u8, w: *mut i32, h: *mut i32, format: *mut i32,
                                                    num_frames: *mut i32, num_levels: *mut i32, fps: *mut i32, path_id: i32) {
    count(C_READ_VBM_HEADER);
    if bitmaps_f_open(f, name, 1, path_id) < 0 {
        let mut error = Text::<256>::new();
        error.lit(b"Unable to open ").str(name).lit(b".  Maybe file doesn't exist.");
        bitmaps_r_error(0, 0x3f9, error.ptr());
    }
    let mut signature = [0u8; 4];
    bitmaps_f_read(f, signature.as_mut_ptr(), 4);
    bitmaps_f_read_int(f);
    *w = bitmaps_f_read_int(f);
    *h = bitmaps_f_read_int(f);
    *format = match bitmaps_f_read_int(f) {
        0 => FORMAT_1555,
        1 => FORMAT_4444,
        _ => FORMAT_565,
    };
    *fps = bitmaps_f_read_int(f);
    *num_frames = bitmaps_f_read_int(f);
    *num_levels = bitmaps_f_read_int(f).wrapping_add(1);
    if Load_mipmaps == 0 {
        *num_levels = 1;
    }
    bitmaps_f_close(f);
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_read_header(name: *const u8, w: *mut i32, h: *mut i32, format: *mut i32, num_levels: *mut i32,
                                                num_frames: *mut i32, fps: *mut i32, size: *mut i32, path_id: i32) -> i32 {
    count(C_READ_HEADER);
    let ty = rs_bitmaps_get_type_from_ext(name);
    *num_levels = 1;
    *fps = 0;
    *num_frames = 1;
    *size = -1;
    let mut bpp = 0;
    match ty {
        TYPE_PCX => {
            let err = bitmaps_fr_pcx_read_header(name, w, h, &mut bpp, null_mut(), path_id);
            if err != 0 {
                image_error_string(err); // the first message is overwritten
                let mut error = Text::<256>::new();
                error.lit(b"Could not open file: ").str(name);
                bitmaps_r_error(0, 0x2a8, error.ptr());
            }
            *format = FORMAT_8_PALETTED;
            ty
        }
        TYPE_TGA => {
            let err = bitmaps_fr_tga_read_header(name, w, h, &mut bpp, path_id);
            if err != 0 {
                image_error_string(err); // the message goes nowhere
                return 0;
            }
            *format = match bpp {
                8 => FORMAT_8_PALETTED,
                16 => FORMAT_1555,
                24 => FORMAT_888,
                32 => FORMAT_8888,
                _ => FORMAT_NONE,
            };
            if Load_mipmaps != 0 {
                let base = find_char(name, b'.').unwrap_or_else(|| strlen(name));
                let mut mw = *w / 2;
                let mut mh = *h / 2;
                while rs_bitmaps_imin(mw, mh) >= 1 {
                    let mut mip_name = Text::<256>::new();
                    mip_name.bytes(name, base).lit(b"-mip").int(*num_levels).lit(b".tga");
                    if mip_name.len() > 40 {
                        return ty;
                    }
                    let (mut mip_w, mut mip_h, mut mip_bpp) = (0, 0, 0);
                    if bitmaps_fr_tga_read_header(mip_name.ptr(), &mut mip_w, &mut mip_h, &mut mip_bpp, path_id) != 0 {
                        break;
                    }
                    if mip_w != mw || mip_h != mh || mip_bpp != bpp {
                        break;
                    }
                    *num_levels += 1;
                    mw /= 2;
                    mh /= 2;
                }
            }
            ty
        }
        TYPE_VBM => {
            bitmaps_fr_read_vbm_header(name, w, h, format, num_frames, num_levels, fps, path_id);
            ty
        }
        TYPE_M2V => {
            *size = bitmaps_fr_m2v_read_header(name, w, h);
            if *size <= 0 {
                return 0;
            }
            *num_frames = 1;
            *num_levels = 1;
            *fps = 0;
            *format = FORMAT_1555;
            ty
        }
        _ => {
            let mut error = Text::<256>::new();
            error.lit(b"Cannot determine bitmap type in bm_read_header for file ").str(name);
            bitmaps_r_error(0, 0x340, error.ptr());
        }
    }
}
/// For a .tga name: switches to name.vbm when that bitmap is loaded (returns its handle) or the file exists (-1).
unsafe fn prefer_vbm(name: &mut Text<256>, path_id: i32) -> i32 {
    count(C_PREFER_VBM);
    if rs_bitmaps_get_type_from_ext(name.ptr()) != TYPE_TGA {
        return -1;
    }
    let dot = rfind_char(name.ptr(), b'.').unwrap_or(0);
    let mut vbm_name = Text::<256>::new();
    vbm_name.bytes(name.ptr(), dot).lit(b".vbm");
    let bm = rs_bitmaps_find(vbm_name.ptr());
    if bm < 0 && bitmaps_f_exists(vbm_name.ptr(), path_id) == 0 {
        return -1;
    }
    name.clear();
    name.str(vbm_name.ptr());
    bm
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_prefer_vbm(name: *mut u8, handle: *mut i32, path_id: i32) {
    let mut t = Text::<256>::new();
    t.str(name);
    *handle = prefer_vbm(&mut t, path_id);
    copy_nonoverlapping(t.ptr(), name, t.len() + 1);
}
#[derive(Default)]
struct Header {
    w: i32,
    h: i32,
    format: i32,
    num_levels: i32,
    num_frames: i32,
    fps: i32,
    size: i32,
}
unsafe fn read_header(name: &Text<256>, d: &mut Header) -> i32 {
    rs_bitmaps_read_header(name.ptr(), &mut d.w, &mut d.h, &mut d.format, &mut d.num_levels, &mut d.num_frames, &mut d.fps,
                           &mut d.size, PATH_ANY)
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_load(name: *const u8, path_id: i32, _unk: i32) -> i32 {
    count(C_LOAD);
    let bm = rs_bitmaps_load_internal(name, path_id, 0);
    if bm_preload_on_load != 0 && bm >= 0 {
        bitmaps_w_gr_page_in(bm, 0);
    }
    bm
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_load_internal(name: *const u8, path_id: i32, force_new: i32) -> i32 {
    count(C_LOAD_INTERNAL);
    if force_new == 0 {
        let bm = rs_bitmaps_find(name);
        if bm >= 0 {
            return bm;
        }
    }
    let path_id = if path_id == -1 { PATH_ANY } else { path_id };
    let mut filename = Text::<256>::new();
    filename.str(name);
    if force_new == 0 {
        let bm = prefer_vbm(&mut filename, path_id);
        if bm >= 0 {
            return bm;
        }
    }
    // The header is read from any path; the entry keeps path_id for bm_lock.
    let mut d = Header::default();
    let ty = read_header(&filename, &mut d);
    if ty == TYPE_NONE {
        return rs_bitmaps_create_missing(name);
    }
    let reduced = bm_reduce_textures != 0 && d.num_levels > 1 && d.num_frames == 1;
    if reduced {
        d.num_levels -= 1;
        d.w >>= 1;
        d.h >>= 1;
    }
    let num_pixels = rs_bitmaps_calc_num_pixels(d.w, d.h, d.num_levels);
    let e;
    if d.num_frames == 1 {
        e = rs_bitmaps_alloc_entry();
        (*e).anim_type = ANIM_NONE;
    } else {
        e = rs_bitmaps_alloc_entries(d.num_frames.wrapping_add(1));
        (*e).anim_type = ANIM_HEADER;
    }
    (*e).ty = ty;
    let index = index_of(e);
    (*e).format = d.format;
    (*e).name = bitmaps_r_names_add(filename.ptr());
    if force_new == 0 {
        (*e).name_checksum = rs_bitmaps_hash_name(filename.ptr());
        rs_bitmaps_hash_insert(e);
    }
    (*e).num_frames = d.num_frames as u8;
    (*e).frames_per_ms = (d.fps as f64 * 0.001f32 as f64) as f32;
    (*e).width = d.w as u16;
    (*e).height = d.h as u16;
    (*e).data = null_mut();
    (*e).palette = null_mut();
    (*e).num_levels = d.num_levels as u8;
    (*e).num_pixels = num_pixels;
    (*e).path_id = path_id;
    (*e).reduced = reduced as u8;
    (*e).total_bytes = if ty == TYPE_M2V { d.size } else { rs_bitmaps_bytes_per_pixel(d.format).wrapping_mul(num_pixels) };
    if rs_bitmaps_fault == 2 {
        (*e).total_bytes += 1;
    }
    if d.num_frames > 1 {
        for i in 0..d.num_frames {
            let f = e.wrapping_add(1 + i as usize);
            (*f).name = null();
            (*f).name_checksum = -1;
            (*f).ty = ty;
            (*f).anim_type = ANIM_FRAME;
            (*f).format = d.format;
            (*f).width = d.w as u16;
            (*f).height = d.h as u16;
            (*f).num_levels = d.num_levels as u8;
            (*f).num_pixels = num_pixels;
            (*f).num_frames = (i + 1) as u8;
            (*f).data = null_mut();
            (*f).palette = null_mut();
            (*f).path_id = path_id;
            (*f).reduced = 0;
            (*f).total_bytes = if ty == TYPE_M2V { d.size } else { rs_bitmaps_bytes_per_pixel(d.format).wrapping_mul(num_pixels) };
        }
    }
    bitmaps_w_exp_bm_loaded(index, if d.num_frames > 1 { d.num_frames + 1 } else { 1 }, filename.ptr(), d.w, d.h, reduced as i32);
    index
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_create_missing(name: *const u8) -> i32 {
    count(C_CREATE_MISSING);
    bm_missing_created = 1;
    let bm = rs_bitmaps_create(FORMAT_888, 32, 32, addr_of_mut!(bm_missing_bitmap_pixels) as *mut u8, null_mut(), -1);
    let e = ent(rs_bitmaps_get_current_frame(bm));
    (*e).name = bitmaps_r_names_add(name);
    (*e).name_checksum = rs_bitmaps_hash_name(name);
    rs_bitmaps_hash_insert(e);
    bm
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_create(format: i32, w: i32, h: i32, data: *mut u8, palette: *mut u8, _a6: i32) -> i32 {
    count(C_CREATE);
    let e = rs_bitmaps_alloc_entry();
    (*e).name = b"USERBMAP\0".as_ptr();
    (*e).name_checksum = -1;
    (*e).ty = TYPE_USER;
    (*e).anim_type = ANIM_NONE;
    (*e).width = w as u16;
    (*e).height = h as u16;
    (*e).num_levels = 1;
    (*e).num_pixels = rs_bitmaps_calc_num_pixels((*e).width as i32, (*e).height as i32, (*e).num_levels as i32);
    (*e).format = format;
    (*e).data = data;
    (*e).palette = palette;
    (*e).total_bytes = rs_bitmaps_bytes_per_pixel(format).wrapping_mul(w).wrapping_mul(h);
    (*e).reduced = 0;
    index_of(e)
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_reload(bm: i32) -> i32 {
    count(C_RELOAD);
    let e = ent(rs_bitmaps_get_current_frame(bm));
    rs_bitmaps_load_internal((*e).name, (*e).path_id, 1)
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_replace_file(bm: i32, name: *const u8, path_id: i32) -> i32 {
    count(C_REPLACE_FILE);
    let e = ent(rs_bitmaps_get_current_frame(bm));
    if (*e).lock_count != 0 || (*e).num_frames > 1 {
        return -1;
    }
    let path_id = if path_id < 0 { PATH_ANY } else { path_id };
    let mut filename = Text::<256>::new();
    filename.str(name);
    prefer_vbm(&mut filename, path_id);
    let mut d = Header::default();
    let ty = read_header(&filename, &mut d);
    if ty == TYPE_NONE || ty == TYPE_M2V || !rs_bitmaps_is_valid_size(d.w, d.h) {
        return -1;
    }
    let mut reduced = false;
    if (*e).reduced != 0 && d.num_levels > 1 && d.num_frames == 1 {
        d.num_levels -= 1;
        reduced = true;
        d.w >>= 1;
        d.h >>= 1;
    }
    if ((*e).num_levels as i32) < d.num_levels {
        d.num_levels = (*e).num_levels as i32;
    }
    let num_pixels = rs_bitmaps_calc_num_pixels(d.w, d.h, d.num_levels);
    if (*e).num_frames as i32 != d.num_frames || (*e).width as i32 != d.w || (*e).height as i32 != d.h
        || (*e).num_levels as i32 != d.num_levels || (*e).num_pixels != num_pixels {
        return -1;
    }
    (*e).ty = ty;
    (*e).name = bitmaps_r_names_add(filename.ptr());
    (*e).name_checksum = rs_bitmaps_hash_name(filename.ptr());
    rs_bitmaps_hash_insert(e);
    (*e).frames_per_ms = (d.fps as f64 * 0.001f32 as f64) as f32;
    (*e).path_id = path_id;
    (*e).format = d.format;
    (*e).reduced = reduced as u8;
    bitmaps_w_gr_mark_texture_dirty(bm);
    0
}

// ---- Loading the pixels -----------------------------------------------------------------------------------------------
/// `new ubyte[n]` with an int count.
unsafe fn new_bytes(n: i32) -> *mut u8 {
    bitmaps_h_new(n as isize as usize)
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_lock(bm: i32, data: *mut *mut u8, palette: *mut *mut u8) -> i32 {
    count(C_LOCK);
    let i = rs_bitmaps_get_current_frame(bm);
    let e = ent(i);
    let ok = match (*e).ty {
        TYPE_USER => true,
        TYPE_PCX => rs_bitmaps_lock_pcx(i),
        TYPE_TGA => rs_bitmaps_lock_tga(i),
        TYPE_VBM => {
            bitmaps_fr_lock_vbm(i);
            true
        }
        TYPE_M2V => rs_bitmaps_lock_m2v(i),
        _ => bitmaps_r_error(0, 0x8e8, b"Unsupported type in bm_lock\0".as_ptr()),
    };
    if !ok {
        return 0;
    }
    *data = (*e).data;
    *palette = (*e).palette;
    (*e).format
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_lock_tga(index: i32) -> bool {
    count(C_LOCK_TGA);
    let e = ent(index);
    let bpp = rs_bitmaps_bytes_per_pixel((*e).format);
    (*e).data = new_bytes(bpp.wrapping_mul((*e).num_pixels));
    if (*e).format == FORMAT_8_PALETTED {
        (*e).palette = new_bytes(PALETTE_BYTES);
    }
    let mut dst = (*e).data;
    let pal = (*e).palette;
    if (*e).num_levels <= 1 && (*e).reduced == 0 {
        return bitmaps_fr_tga_read_bitmap((*e).name, dst, pal, (*e).path_id) == 0;
    }
    let bpp = rs_bitmaps_bytes_per_pixel((*e).format);
    let mut w = (*e).width as i32;
    let mut h = (*e).height as i32;
    let base = find_char((*e).name, b'.').unwrap_or_else(|| strlen((*e).name));
    let mut i = 0;
    while i < (*e).num_levels as i32 {
        let mut filename = Text::<0x400>::new();
        if (*e).reduced != 0 {
            filename.bytes((*e).name, base).lit(b"-mip").int(i + 1).lit(b".tga");
        } else if i == 0 {
            filename.str((*e).name);
        } else {
            filename.bytes((*e).name, base).lit(b"-mip").int(i).lit(b".tga");
        }
        bitmaps_fr_tga_read_bitmap(filename.ptr(), dst, pal, (*e).path_id); // not checked
        dst = dst.wrapping_offset(h.wrapping_mul(w).wrapping_mul(bpp) as isize);
        w /= 2;
        h /= 2;
        i += 1;
    }
    true
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_lock_vbm(f: *mut File, index: i32) {
    count(C_LOCK_VBM);
    let e = ent(index);
    let bpp = rs_bitmaps_bytes_per_pixel((*e).format);
    if (*e).anim_type == ANIM_NONE {
        bitmaps_f_open(f, (*e).name, 1, (*e).path_id);
        bitmaps_f_seek(f, 0x20, 0);
        let bytes = (*e).num_pixels.wrapping_mul(bpp);
        (*e).data = new_bytes(bytes);
        if (*e).reduced != 0 {
            // past the full-size level
            let s = ((*e).height as i32).wrapping_mul((*e).width as i32);
            bitmaps_f_seek(f, s.wrapping_mul(bpp).wrapping_mul(4), 1);
        }
        bitmaps_f_read(f, (*e).data, bytes);
        bitmaps_f_close(f);
    } else {
        let hdr = e.wrapping_sub((*e).num_frames as usize);
        if (*hdr).data.is_null() {
            bitmaps_f_open(f, (*hdr).name, 1, (*e).path_id);
            bitmaps_f_seek(f, 0x20, 0);
            let size = ((*hdr).num_frames as i32).wrapping_mul(bpp).wrapping_mul((*hdr).num_pixels);
            (*hdr).data = new_bytes(size);
            bitmaps_f_read(f, (*hdr).data, size);
            bitmaps_f_close(f);
            for i in 1..=(*hdr).num_frames as usize {
                let frame = hdr.wrapping_add(i);
                let at = ((*frame).num_frames as i32 - 1).wrapping_mul((*frame).num_pixels).wrapping_mul(bpp);
                (*frame).data = (*hdr).data.wrapping_offset(at as isize);
            }
            (*hdr).lock_count = (*hdr).num_frames;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_lock_pcx(index: i32) -> bool {
    count(C_LOCK_PCX);
    let e = ent(index);
    (*e).data = new_bytes(rs_bitmaps_bytes_per_pixel((*e).format).wrapping_mul((*e).num_pixels));
    if (*e).format == FORMAT_8_PALETTED {
        (*e).palette = new_bytes(PALETTE_BYTES);
    }
    bitmaps_fr_pcx_read_bitmap((*e).name, (*e).data, (*e).palette, (*e).path_id) == 0
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_lock_m2v(index: i32) -> bool {
    count(C_LOCK_M2V);
    let e = ent(index);
    bitmaps_fr_m2v_read_bitmap((*e).name, addr_of_mut!((*e).data)) != 0
}

// ---- .tga ---------------------------------------------------------------------------------------------------------------
#[derive(Default)]
struct TgaHeader {
    id_length: u8,
    colormap_type: u8,
    image_type: u8,
    colormap_length: i16,
    width: i16,
    height: i16,
    bits: u8,
    descriptor: u8,
}
/// The 18-byte header, field by field.
unsafe fn read_tga_header(f: *mut File) -> TgaHeader {
    let mut t = TgaHeader::default();
    t.id_length = bitmaps_f_read_int8(f) as u8;
    t.colormap_type = bitmaps_f_read_int8(f) as u8;
    t.image_type = bitmaps_f_read_int8(f) as u8;
    bitmaps_f_read_int16(f); // the colour map's first entry
    t.colormap_length = bitmaps_f_read_int16(f);
    bitmaps_f_read_int8(f); // the colour map's depth
    bitmaps_f_read_int16(f); // the x and y origin
    bitmaps_f_read_int16(f);
    t.width = bitmaps_f_read_int16(f);
    t.height = bitmaps_f_read_int16(f);
    t.bits = bitmaps_f_read_int8(f) as u8;
    t.descriptor = bitmaps_f_read_int8(f) as u8;
    t
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_tga_read_header(f: *mut File, name: *const u8, w: *mut i32, h: *mut i32, bpp: *mut i32,
                                                    path_id: i32) -> i32 {
    count(C_TGA_READ_HEADER);
    if bitmaps_f_open(f, name, 1, path_id) < 0 {
        if find_char(name, b'.').is_some() {
            return 1;
        }
        let mut filename = Text::<512>::new();
        filename.str(name).lit(b".tga");
        if bitmaps_f_open(f, filename.ptr(), 1, path_id) != 0 {
            return 1;
        }
    }
    tga_last_path_id = bitmaps_f_path_id(f);
    let t = read_tga_header(f);
    if bitmaps_f_error(f) != 0 {
        bitmaps_f_close(f);
        return 1;
    }
    *w = t.width as i32;
    *h = t.height as i32;
    *bpp = t.bits as i32;
    bitmaps_f_close(f);
    0
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_tga_read_bitmap(f: *mut File, name: *const u8, data: *mut u8, palette: *mut u8, path_id: i32) -> i32 {
    count(C_TGA_READ_BITMAP);
    if bitmaps_f_open(f, name, 1, path_id) < 0 {
        let mut filename = [0u8; 256];
        bitmaps_r_file_change_ext(filename.as_mut_ptr(), name, b".tga\0".as_ptr());
        if bitmaps_f_open(f, filename.as_ptr(), 1, path_id) < 0 && bitmaps_f_open(f, filename.as_ptr(), 1, PATH_ANY) < 0 {
            let mut error = Text::<256>::new();
            error.lit(b"Could not open file: ").str(filename.as_ptr());
            bitmaps_r_error(1, 598, error.ptr());
        }
    }
    tga_last_path_id = bitmaps_f_path_id(f);
    let t = read_tga_header(f);
    if bitmaps_f_error(f) != 0
        || !matches!(t.bits, 8 | 16 | 24 | 32)
        || !matches!(t.descriptor & 0xf, 0 | 1 | 8)
        || !matches!(t.image_type, 1 | 2 | 3 | 9 | 10 | 11)
    {
        bitmaps_f_close(f);
        return 1;
    }
    // To the absolute offset id_length, not past the header (the original's).
    if t.id_length > 0 && bitmaps_f_seek(f, t.id_length as i32, 0) < 0 {
        bitmaps_f_close(f);
        return 1;
    }
    if t.colormap_type != 0 {
        let mut i = 0;
        while i < t.colormap_length as i32 {
            let c = palette.wrapping_add(i as usize * 3);
            *c.wrapping_add(2) = bitmaps_f_read_uint8(f);
            *c.wrapping_add(1) = bitmaps_f_read_uint8(f);
            *c = bitmaps_f_read_uint8(f);
            i += 1;
        }
        while i < 256 {
            palette.wrapping_add(i as usize * 3).write_bytes(0, 3);
            i += 1;
        }
    }
    let size = bitmaps_f_size(f).wrapping_sub(bitmaps_f_tell(f));
    let buf = new_bytes(size);
    let mut src = buf;
    bitmaps_f_read(f, buf, size);

    let pixel_size = (t.bits >> 3) as i32;
    let width = t.width as i32;
    let height = t.height as i32;
    let row_bytes = width * pixel_size;
    // Types 3 and 11 (grey) are accepted and not decoded.
    if matches!(t.image_type, 1 | 2 | 9 | 10) {
        for y in 0..height.max(0) {
            let line = if t.descriptor & 0x20 != 0 { y } else { height - 1 - y };
            let mut row = data.wrapping_offset(line.wrapping_mul(row_bytes) as isize);
            if t.image_type < 3 {
                copy_pixels_advance(width, &mut row, &mut src, pixel_size);
            } else {
                src = src.offset(tga_rle_decode(row, src, width, pixel_size) as isize);
            }
        }
        if rs_bitmaps_fault == 1 {
            *data ^= 0x40;
        }
    }
    bitmaps_h_delete(buf);
    bitmaps_f_close(f);
    0
}

// ---- .pcx ---------------------------------------------------------------------------------------------------------------
/// pcx_header: 128 bytes, read whole.
#[repr(C)]
struct PcxHeader {
    manufacturer: i8,
    version: i8,
    encoding: i8,
    bits_per_pixel: i8,
    xmin: i16,
    ymin: i16,
    xmax: i16,
    ymax: i16,
    _0c: [u8; 0x35],
    nplanes: i8,
    bytes_per_line: i16,
    _44: [u8; 0x3c],
}
const _: () = assert!(size_of::<PcxHeader>() == 0x80 && offset_of!(PcxHeader, xmin) == 4 && offset_of!(PcxHeader, nplanes) == 0x41
    && offset_of!(PcxHeader, bytes_per_line) == 0x42);
impl PcxHeader {
    fn new() -> Self {
        unsafe { core::mem::zeroed() }
    }
    fn width(&self) -> i32 {
        self.xmax as i32 - self.xmin as i32 + 1
    }
    fn height(&self) -> i32 {
        self.ymax as i32 - self.ymin as i32 + 1
    }
}
/// Opens the file and reads its header; 0, or the error code with the file closed.
unsafe fn pcx_open(f: *mut File, name: *const u8, path_id: i32, d: &mut PcxHeader) -> i32 {
    if bitmaps_f_open(f, name, 1, path_id) < 0 {
        let mut filename = [0u8; 256];
        bitmaps_r_file_change_ext(filename.as_mut_ptr(), name, b".pcx\0".as_ptr());
        if bitmaps_f_open(f, filename.as_ptr(), 1, path_id) < 0 {
            return 1;
        }
    }
    bitmaps_f_read(f, d as *mut PcxHeader as *mut u8, 0x80);
    if bitmaps_f_error(f) != 0 {
        bitmaps_f_close(f);
        return 2;
    }
    if d.manufacturer != 10 || d.encoding != 1 || d.nplanes != 1 || d.bits_per_pixel != 8 || d.version != 5 {
        bitmaps_f_close(f);
        return 3;
    }
    0
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_pcx_read_header(f: *mut File, name: *const u8, w: *mut i32, h: *mut i32, bpp: *mut i32,
                                                    palette: *mut u8, path_id: i32) -> i32 {
    count(C_PCX_READ_HEADER);
    let mut d = PcxHeader::new();
    let err = pcx_open(f, name, path_id, &mut d);
    if err != 0 {
        return err;
    }
    if !w.is_null() {
        *w = d.width();
    }
    if !h.is_null() {
        *h = d.height();
    }
    if !bpp.is_null() {
        *bpp = 8;
    }
    if !palette.is_null() {
        bitmaps_f_seek(f, bitmaps_f_size(f).wrapping_sub(PALETTE_BYTES), 0);
        bitmaps_f_read(f, palette, PALETTE_BYTES);
    }
    bitmaps_f_close(f);
    0
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_pcx_read_bitmap(f: *mut File, name: *const u8, data: *mut u8, palette: *mut u8, path_id: i32) -> i32 {
    count(C_PCX_READ_BITMAP);
    let mut d = PcxHeader::new();
    let err = pcx_open(f, name, path_id, &mut d);
    if err != 0 {
        return err;
    }
    bitmaps_f_seek(f, bitmaps_f_size(f).wrapping_sub(PALETTE_BYTES), 0);
    bitmaps_f_read(f, palette, PALETTE_BYTES);
    bitmaps_f_seek(f, 0x80, 0);
    let mut buffer = [0u8; 0x400];
    bitmaps_f_read(f, buffer.as_mut_ptr(), 0x400);
    if bitmaps_f_error(f) != 0 {
        bitmaps_f_close(f);
        return 4;
    }
    pcx_decode(data, d.width(), d.height(), d.bytes_per_line as i32, &mut buffer, |b| {
        bitmaps_f_read(f, b.as_mut_ptr(), 0x400);
    });
    bitmaps_f_close(f);
    0
}

// ---- .m2v ---------------------------------------------------------------------------------------------------------------
unsafe fn m2v_open(f: *mut File, name: *const u8) -> bool {
    if bitmaps_f_open(f, name, 1, PATH_ANY) < 0 {
        let mut filename = [0u8; 256];
        bitmaps_r_file_change_ext(filename.as_mut_ptr(), name, b".m2v\0".as_ptr());
        if bitmaps_f_open(f, filename.as_ptr(), 1, PATH_ANY) < 0 {
            return false;
        }
    }
    true
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_m2v_read_header(f: *mut File, name: *const u8, w: *mut i32, h: *mut i32) -> i32 {
    count(C_M2V_READ_HEADER);
    if !m2v_open(f, name) {
        return 0;
    }
    let size = bitmaps_f_size(f);
    let mut header = [0u8; 8];
    bitmaps_f_read(f, header.as_mut_ptr(), 8);
    if bitmaps_f_error(f) != 0 {
        bitmaps_f_close(f);
        return 0;
    }
    // the size word, big endian: 12 bits width, 12 bits height, aspect and frame rate
    let v = u32::from_be_bytes([header[4], header[5], header[6], header[7]]);
    *w = (v >> 20) as i32;
    *h = ((v >> 8) & 0xfff) as i32;
    bitmaps_f_close(f);
    size
}
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_m2v_read_bitmap(f: *mut File, name: *const u8, data: *mut *mut u8) -> i32 {
    count(C_M2V_READ_BITMAP);
    if !m2v_open(f, name) {
        return 0;
    }
    let size = bitmaps_f_size(f);
    *data = new_bytes(size);
    if (*data).is_null() {
        return 0;
    }
    bitmaps_f_read(f, *data, size);
    if bitmaps_f_error(f) != 0 {
        bitmaps_f_close(f);
        bitmaps_h_delete(*data); // *data keeps the freed pointer
        return 0;
    }
    bitmaps_f_close(f);
    size
}

// ---- The JPEG writer ----------------------------------------------------------------------------------------------------
/// libjpeg 6b's jpeg_compress_struct (0x208 bytes in the 64-bit library): the fields this writer sets.
#[repr(C, align(8))]
struct JpegCompress {
    err: *mut c_void,
    _08: [u8; 0x28],
    image_width: u32,
    image_height: u32,
    input_components: i32,
    in_color_space: i32,
    _40: [u8; 0xd4],
    dct_method: i32,
    _118: [u8; 0xf0],
}
const _: () = assert!(size_of::<JpegCompress>() == 0x208 && offset_of!(JpegCompress, image_width) == 0x30
    && offset_of!(JpegCompress, dct_method) == 0x114);
#[repr(C, align(8))]
struct JpegError([u8; 0xa8]);
const JCS_RGB: i32 = 2;
const JDCT_FLOAT: i32 = 2;
extern "C" {
    fn fopen(name: *const u8, mode: *const u8) -> *mut c_void;
    fn fclose(fp: *mut c_void) -> i32;
    fn jpeg_std_error(err: *mut JpegError) -> *mut c_void;
    fn jpeg_CreateCompress(c: *mut JpegCompress, version: i32, size: usize);
    fn jpeg_destroy_compress(c: *mut JpegCompress);
    fn jpeg_finish_compress(c: *mut JpegCompress);
    fn jpeg_start_compress(c: *mut JpegCompress, write_all_tables: i32);
    fn jpeg_write_scanlines(c: *mut JpegCompress, rows: *mut *mut u8, n: u32) -> u32;
    fn jpeg_set_defaults(c: *mut JpegCompress);
    fn jpeg_stdio_dest(c: *mut JpegCompress, fp: *mut c_void);
}
const JPEG_ROWS: usize = 1024;
/// R, G, B bytes, w * 3 a row, top-down. The C++'s table holds 1,024 rows and a taller picture overruns the stack (C290):
/// here it is written 1,024 rows at a time, and counted.
#[no_mangle]
pub unsafe extern "C" fn rs_bitmaps_jpeg_write_file(name: *const u8, rgb: *mut u8, w: i32, h: i32) {
    count(C_JPEG_WRITE_FILE);
    let fp = fopen(name, b"wb\0".as_ptr());
    if fp.is_null() {
        return;
    }
    if h > JPEG_ROWS as i32 {
        count(C_EV_JPEG_TALL);
    }
    let mut cinfo: JpegCompress = core::mem::zeroed();
    let mut jerr: JpegError = core::mem::zeroed();
    cinfo.err = jpeg_std_error(&mut jerr);
    jpeg_CreateCompress(&mut cinfo, 62, size_of::<JpegCompress>());
    jpeg_stdio_dest(&mut cinfo, fp);
    cinfo.image_width = w as u32;
    cinfo.image_height = h as u32;
    cinfo.input_components = 3;
    cinfo.in_color_space = JCS_RGB;
    jpeg_set_defaults(&mut cinfo);
    cinfo.dct_method = JDCT_FLOAT;
    jpeg_start_compress(&mut cinfo, 1);
    let mut rows = [null_mut::<u8>(); JPEG_ROWS];
    let mut y = 0;
    loop {
        let n = (h - y).clamp(0, JPEG_ROWS as i32);
        for i in 0..n {
            rows[i as usize] = rgb.wrapping_offset((y + i).wrapping_mul(w).wrapping_mul(3) as isize);
        }
        jpeg_write_scanlines(&mut cinfo, rows.as_mut_ptr(), n as u32);
        y += n;
        if y >= h {
            break;
        }
    }
    jpeg_finish_compress(&mut cinfo);
    fclose(fp);
    jpeg_destroy_compress(&mut cinfo);
}
