//! Round 10 of the parallel Rust port (2026-12-18): level loading and the frame unit: game/s3d.cpp,
//! game/unnamed_alt_textures_0x4aac10.cpp, game/unnamed_frame_0x4323e0.cpp. Notes: src/rust/notes/level_load.md; glue:
//! src/decomp/modern/rust_level_load.cpp.
//!
//! - The data stays the C++'s (`level_s3d`, the cursors, the level pool, the flags of the frame unit): plain global
//!   names. The structures are mirrored with size and offset asserts (the glue asserts the C++'s).
//! - `level_load_f_*`: File's members; `level_load_r_*`: calls made live in every mode (reads and pure helpers);
//!   `level_load_w_*`: calls that act on the world, recorded and replayed in --rust-check; `level_load_h_*`: the heap.
//! - Every array is reached through raw pointers, so an index out of range reads what the C++ reads.
//! - `File f` (level_load_s3d) and `TextFile tf` (alt_textures_parse_table) have destructors: the glue owns the objects.
//!
//! The structures and the extern declarations: level_load/decl.rs.
#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, clippy::all)]

use crate::glue::{cvtt, sqrt_f64};
use core::mem::{size_of, MaybeUninit};
use core::ptr::{addr_of, addr_of_mut, null, null_mut};

#[path = "level_load/decl.rs"]
mod decl;
use decl::*;

// ---- The counters, one per function, in the order of engine/rust/level_load_rust.h's list ------------------------------
macro_rules! fns {
    ($($n:ident),* $(,)?) => { fns!(@c 0usize; $($n,)*); };
    (@c $i:expr; $n:ident, $($r:ident,)*) => { const $n: usize = $i; fns!(@c $i + 1; $($r,)*); };
    (@c $i:expr;) => { pub const F_COUNT: usize = $i; };
}
fns!(
    F_CMD_TEST_MESHES, F_CMD_LOAD_LIGHTMAPS, F_CMD_P3D, F_LMAP_RESET_HANDLER, F_LMAP_RESET_ALL, F_LMAP_OFF_HANDLER,
    F_LMAP_OFF_ALL, F_LEVEL_CLEAR, F_LEVEL_LOAD, F_READ_GEOMETRY, F_READ_MESHES, F_LOAD_LIGHTMAP, F_READ_VERTEX_SET,
    F_READ_NAVPOINT, F_READ_NAMED_PATH, F_READ_LIGHT, F_READ_VIS_SET, F_READ_TEXTURE_NAMES, F_READ_HEADER, F_MARK_ALPHA,
    F_LOAD_TEXTURES, F_ALLOC, F_LEVEL_FREE, F_PAGE_IN, F_READ_FACE, F_READ_FACES, F_READ_MESH_REF, F_READ_MESH_REFS,
    F_READ_BOX, F_READ_BOXES, F_DOOR_CLEAR3, F_READ_DOOR, F_READ_COLOR, F_READ_TEXTURED, F_READ_TEXTURED_S, F_ALT_PARSE,
    F_ALT_FREE, F_ALT_FIND, F_ALT_FIND_ENTRY, F_CMD_FRAMERATE, F_SCREENSHOT_HOOK, F_SCREENSHOT, F_PAUSE, F_UNPAUSE, F_POLL,
    F_UI_POLL, F_INPUT_FLUSH, F_FRAME_END, F_LOADING_ICON, F_PAUSE_DEC, F_PAUSE_INC, F_IS_PAUSED, F_LOAD_CURSORS,
    F_CURSOR_TYPE, F_CURSOR_DRAW, F_INPUT_OFF, F_INPUT_ON, F_CMD_HUD_INFO, F_CMD_TARGA, F_CMD_NET_STATS, F_CMD_GR_INFO,
);
const _: () = assert!(F_COUNT == 61);
rs_counters!(rs_level_load_counters, LevelLoadCounters, F_COUNT);

// ---- Small helpers --------------------------------------------------------------------------------------------------------
#[inline(always)]
fn w(x: f32) -> f64 {
    x as f64
}
#[inline(always)]
fn low(c: u8) -> u8 {
    if c >= b'A' && c <= b'Z' {
        c + 32
    } else {
        c
    }
}
/// _strnicmp in the C locale, as "equal or not" (the only use here).
unsafe fn same_n(a: cstr, b: cstr, n: usize) -> bool {
    let mut i = 0;
    while i < n {
        let (x, y) = (low(*a.add(i)), low(*b.add(i)));
        if x != y {
            return false;
        }
        if x == 0 {
            return true;
        }
        i += 1;
    }
    true
}
unsafe fn same(a: cstr, b: cstr) -> bool {
    same_n(a, b, usize::MAX)
}
unsafe fn strlen(s: cstr) -> usize {
    let mut n = 0;
    while *s.add(n) != 0 {
        n += 1;
    }
    n
}
unsafe fn strcpy(d: *mut u8, s: cstr) {
    let mut n = 0;
    loop {
        let c = *s.add(n);
        *d.add(n) = c;
        if c == 0 {
            return;
        }
        n += 1;
    }
}
/// sprintf into a buffer: the parts in order, then the terminator.
struct Out(*mut u8);
impl Out {
    unsafe fn s(&mut self, t: &[u8]) -> &mut Self {
        core::ptr::copy_nonoverlapping(t.as_ptr(), self.0, t.len());
        self.0 = self.0.add(t.len());
        self
    }
    unsafe fn z(&mut self, t: cstr) -> &mut Self {
        let n = strlen(t);
        core::ptr::copy_nonoverlapping(t, self.0, n);
        self.0 = self.0.add(n);
        self
    }
    /// %0<width>d
    unsafe fn d(&mut self, v: i32, width: usize) -> &mut Self {
        let mut b = [0u8; 12];
        let digits = b.as_mut_ptr();
        let mut n = 0;
        let mut u = v.unsigned_abs();
        loop {
            *digits.add(n) = b'0' + (u % 10) as u8;
            n += 1;
            u /= 10;
            if u == 0 {
                break;
            }
        }
        let mut k = n;
        if v < 0 {
            self.s(b"-");
            k += 1;
        }
        while k < width {
            self.s(b"0");
            k += 1;
        }
        while n > 0 {
            n -= 1;
            *self.0 = *digits.add(n);
            self.0 = self.0.add(1);
        }
        self
    }
    unsafe fn end(&mut self) {
        *self.0 = 0;
    }
}
#[inline(always)]
fn at<T>(p: *mut T, i: i32) -> *mut T {
    p.wrapping_offset(i as isize)
}
/// n * sizeof(T) of `new T[n]` as clang computes it: the count sign-extended; a negative one (only the arrays without
/// a test of their own count) asks for SIZE_MAX, except for one-byte elements.
fn bytes_of<T>(n: i32) -> usize {
    if n < 0 && size_of::<T>() != 1 {
        usize::MAX
    } else {
        (n as isize as usize).wrapping_mul(size_of::<T>())
    }
}
unsafe fn new_array<T>(n: i32) -> *mut T {
    level_load_h_new_array(bytes_of::<T>(n)) as *mut T
}

// ---- The console commands --------------------------------------------------------------------------------------------------
const ARG_NONE: i32 = 0x01;
const ARG_TRUE: i32 = 0x40;
const ARG_FALSE: i32 = 0x80;

/// The console's bool command macro. `name` and `var_name` end with a NUL.
unsafe fn bool_command(var: *mut u8, name: &[u8], var_name: &[u8]) {
    let sb = addr_of_mut!(string_buffer) as *mut u8;
    let (name, var_name) = (name.as_ptr(), var_name.as_ptr());
    if addr_of!(calling_a_command_function).read_volatile() != 0 {
        level_load_w_process_command(ARG_TRUE | ARG_FALSE | ARG_NONE);
        let a = addr_of!(arg_type).read_volatile() as i32;
        if a & ARG_TRUE != 0 {
            *var = 1;
        } else if a & ARG_FALSE != 0 {
            *var = 0;
        } else if a & ARG_NONE != 0 {
            *var ^= 1;
        }
    }
    if addr_of!(doing_help_for_comand).read_volatile() != 0 {
        Out(sb)
            .s(b"Usage: ")
            .z(name)
            .s(b" [bool]\nSets ")
            .z(var_name)
            .s(b" to true or false. If nothing passed, then toggles it\n")
            .end();
        level_load_w_print_to_console(sb, 0);
    }
    if addr_of!(checking_status_for_command).read_volatile() != 0 {
        let state: &[u8] = if *var != 0 { b" is TRUE\n" } else { b" is FALSE\n" };
        Out(sb).z(name).s(state).end();
        level_load_w_print_to_console(sb, 0);
    }
}

macro_rules! command {
    ($f:ident, $c:ident, $var:ident, $name:expr, $var_name:expr) => {
        #[no_mangle]
        pub unsafe extern "C" fn $f() {
            count($c);
            bool_command(addr_of_mut!($var), $name, $var_name);
        }
    };
}
command!(rs_level_load_cmd_test_meshes_on_load, F_CMD_TEST_MESHES, Test_meshes_on_load, b"test_meshes_on_load\0", b"Test_meshes_on_load\0");
command!(rs_level_load_cmd_load_lightmaps, F_CMD_LOAD_LIGHTMAPS, S3d_load_lightmaps, b"load_lightmaps\0", b"S3d_load_lightmaps\0");
command!(rs_level_load_cmd_p3d_files, F_CMD_P3D, P3D_files, b"p3d_files\0", b"P3D_files\0");
command!(rs_level_load_cmd_show_framerate, F_CMD_FRAMERATE, Gamewide_show_framerate, b"show_framerate\0", b"Gamewide_show_framerate\0");
command!(rs_level_load_cmd_show_hud_info, F_CMD_HUD_INFO, Gamewide_show_hud_info, b"show_hud_info\0", b"Gamewide_show_hud_info\0");
command!(rs_level_load_cmd_targa, F_CMD_TARGA, Print_screen_as_targa, b"targa\0", b"Print_screen_as_targa\0");
command!(rs_level_load_cmd_net_stats, F_CMD_NET_STATS, Gamewide_show_net_stats, b"net_stats\0", b"Gamewide_show_net_stats\0");
command!(rs_level_load_cmd_gr_info, F_CMD_GR_INFO, Gamewide_show_gr_info, b"gr_info\0", b"Gamewide_show_gr_info\0");

#[no_mangle]
pub unsafe extern "C" fn rs_level_load_lmap_reset_handler() {
    count(F_LMAP_RESET_HANDLER);
    rs_level_load_lmap_reset_all();
}
/// 0x46e0d0
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_lmap_reset_all() {
    count(F_LMAP_RESET_ALL);
    let l = addr_of!(level_s3d);
    let mut i = 0;
    while i < (*l).num_meshes {
        (*at((*l).meshes, i)).flags &= !0x80000;
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_lmap_off_handler() {
    count(F_LMAP_OFF_HANDLER);
    rs_level_load_lmap_off_all();
}
/// 0x46e150
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_lmap_off_all() {
    count(F_LMAP_OFF_ALL);
    let l = addr_of!(level_s3d);
    let mut i = 0;
    while i < (*l).num_meshes {
        (*at((*l).meshes, i)).flags |= 0x80000;
        i += 1;
    }
}

// ---- The loader -----------------------------------------------------------------------------------------------------------
/// 0x46e1a0
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_s3d_level_clear(level: *mut s3d_level) {
    count(F_LEVEL_CLEAR);
    core::ptr::write_bytes(level as *mut u8, 0, size_of::<s3d_level>());
}

static CARPETS: [&[u8]; 12] = [
    b"Carpet01-End02\0",
    b"Carpet01-End02-02\0",
    b"Carpet01-End02-03\0",
    b"Carpet01-End07\0",
    b"Carpet01-End15\0",
    b"Carpet01-End16\0",
    b"Carpet01-Tile\0",
    b"Carpet01-Tile17\0",
    b"Carpet02-02\0",
    b"Tapestry01-01-LCF\0",
    b"Tapestry01-06-LCF\0",
    b"Tapestry01-08-LCF\0",
];

/// 0x46e1b0; `f` is the glue's File local (its destructor closes the file after an early return).
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_level_load_s3d(f: *mut File, filename: cstr, level: *mut s3d_level, names_size: i32) -> i32 {
    count(F_LEVEL_LOAD);
    let l = level;
    level_load_w_effects_reset_level();
    rs_level_load_s3d_level_clear(l);
    if level_load_f_open(f, filename) < 0 {
        return -1;
    }
    let start_mem = mem_bytes_allocated;
    level_load_h_names_allocate(addr_of_mut!((*l).names), names_size);
    (*l).filename = level_load_r_names_add(addr_of_mut!((*l).names), filename);
    s3d_version_flag = same(filename, b"ionaext.s3d\0".as_ptr()) as u8;
    let mut id = [0u8; 4];
    level_load_f_read(f, id.as_mut_ptr(), 4);
    if id != *b"S3DF" {
        level_load_f_close(f);
        return -1;
    }
    if !rs_level_load_s3d_read_header(l, f) {
        level_load_f_close(f);
        return -1;
    }
    rs_level_load_s3d_alloc_level_arrays(l);
    rs_level_load_s3d_read_texture_names(l, f);
    level_load_w_progress_update(0);
    rs_level_load_s3d_load_lightmap(l, f);
    level_load_w_progress_update(0);
    let mut i = 0;
    while i < (*l).num_geometry {
        rs_level_load_s3d_read_geometry(l, at((*l).geometry, i), f);
        level_load_w_progress_update(0);
        i += 1;
    }
    level_load_r_set_pool(1);
    i = 0;
    while i < (*l).num_geometry {
        level_load_r_geom_block_read(addr_of_mut!((*at((*l).geometry, i)).block), f);
        i += 1;
    }
    level_load_r_set_pool(0);
    i = 0;
    while i < (*l).num_meshes {
        rs_level_load_s3d_read_meshes(l, at((*l).meshes, i), f);
        level_load_w_progress_update(0);
        i += 1;
    }

    // The palace interior's carpets and tapestries.
    if same_n(filename, b"lpalaceint02".as_ptr(), 12) {
        i = 0;
        while i < (*l).num_meshes {
            let m = at((*l).meshes, i);
            let name = (*m).name;
            if (same_n(name, b"carp".as_ptr(), 4) || same_n(name, b"tape".as_ptr(), 4))
                && CARPETS.iter().any(|c| same(name, c.as_ptr()))
            {
                (*m).flags |= 0x200000;
            }
            i += 1;
        }
    }

    i = 0;
    while i < (*l).num_vertex_sets {
        rs_level_load_s3d_read_vertex_set(l, at((*l).vertex_sets, i), f);
        i += 1;
    }
    i = 0;
    while i < (*l).num_navpoints {
        let np = at((*l).navpoints, i);
        rs_level_load_s3d_read_navpoint(l, np, f);
        let name = (*np).name;
        if same_n(name, b"$npc".as_ptr(), 4) || same_n(name, b"$hostile".as_ptr(), 8) || same_n(name, b"$player".as_ptr(), 7) {
            level_load_w_level_add_navpoint(np);
        }
        level_load_w_progress_update(0);
        i += 1;
    }
    i = 0;
    while i < (*l).num_named_paths {
        rs_level_load_s3d_read_named_path(l, at((*l).named_paths, i), f);
        level_load_w_progress_update(0);
        i += 1;
    }
    i = 0;
    while i < (*l).num_door_records {
        rs_level_load_s3d_read_door(l, f, at((*l).door_records, i));
        i += 1;
    }
    i = 0;
    while i < (*l).num_lights {
        rs_level_load_s3d_read_light(at((*l).lights, i), f);
        level_load_w_progress_update(0);
        i += 1;
    }
    i = 0;
    while i < (*l).num_vis_sets {
        let vs = at((*l).vis_sets, i);
        rs_level_load_s3d_read_vis_set(l, vs, f);
        level_load_w_progress_update(0);
        if same_n((*vs).name, b"$vis".as_ptr(), 4) {
            let mut j = 0;
            while j < (*vs).count as i32 {
                (*at((*l).meshes, *at((*vs).indices, j))).flags |= 0x4000;
                j += 1;
            }
        }
        i += 1;
    }
    i = 0;
    while i < (*l).num_color_records {
        rs_level_load_s3d_read_color_record(f, at((*l).color_records, i));
        i += 1;
    }
    if (*l).num_textured != 0 {
        if rs_level_load_s3d_read_textured_records(f, (*l).textured, (*l).num_textured as u32) != 0 {
            return -1;
        }
    } else {
        (*l).textured = null_mut();
    }
    let result = level_load_f_close(f);

    // The door name index (door_find_by_name): a door takes the name of its named path.
    i = 0;
    while i < (*l).num_door_records {
        let dn = at((*l).door_names, i);
        (*dn).door = i;
        let path = (*at((*l).door_records, i)).named_path;
        (*dn).name = if path >= 0 { (*at((*l).named_paths, path as i32)).name } else { b"\0".as_ptr() };
        i += 1;
    }
    level_load_r_sort_names((*l).door_names, (*l).num_door_records);
    rs_level_load_s3d_load_textures(l);
    rs_level_load_s3d_mark_alpha_meshes(l);

    // $vis_base: the level objects that no $vis set names. With no such object the deleted pointer stays behind the
    // zero count, and the next load deletes it again (the original's; notes).
    let vb = addr_of_mut!(level_vis_base);
    if level_vis_base_built != 0 && !(*vb).indices.is_null() {
        level_load_h_delete((*vb).indices as *mut u8);
    } else {
        (*vb).name = b"$vis_base\0".as_ptr();
    }
    (*vb).count = 0;
    i = 0;
    while i < (*l).num_meshes {
        if (*at((*l).meshes, i)).flags & 0x4000 == 0 {
            (*vb).count = (*vb).count.wrapping_add(1);
        }
        i += 1;
    }
    if (*vb).count != 0 {
        (*vb).indices = new_array::<i32>((*vb).count as i32);
        if (*vb).indices.is_null() {
            return -1;
        }
    }
    level_vis_base_built = 1;
    let mut j = 0;
    i = 0;
    while i < (*l).num_meshes {
        let m = at((*l).meshes, i);
        if (*m).flags & 0x4000 == 0 {
            *at((*vb).indices, j) = i;
            j += 1;
        }
        (*m).flags &= !0x6000;
        i += 1;
    }
    (*l).flags |= 1;
    level_s3d_mem = level_s3d_mem.wrapping_add(mem_bytes_allocated.wrapping_sub(start_mem));
    result
}

/// The name field most records start with: read into a 0x20-byte buffer and added to the level's string pool, or
/// written from the record.
unsafe fn sync_name(level: *mut s3d_level, name: *mut *mut u8, f: *mut File) {
    if level_load_f_check_flags(f, 1) != 0 {
        let mut buf = MaybeUninit::<[u8; 0x20]>::uninit();
        let b = buf.as_mut_ptr() as *mut u8;
        level_load_f_sync_string_buf(f, b, 0x20);
        *name = level_load_r_names_add(addr_of_mut!((*level).names), b);
    } else {
        level_load_f_sync_string_buf(f, *name, -1);
    }
}

/// 0x46e910
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_s3d_read_geometry(level: *mut s3d_level, g: *mut s3d_geometry, f: *mut File) {
    count(F_READ_GEOMETRY);
    sync_name(level, addr_of_mut!((*g).name), f);
    level_load_f_sync_int(f, addr_of_mut!((*g)._unk04));
    level_load_f_sync_int(f, addr_of_mut!((*g).num_vertices));
    level_load_f_sync_int(f, addr_of_mut!((*g).num_faces));
    level_load_f_sync_int(f, addr_of_mut!((*g)._unk50));
    level_load_f_sync_vector(f, addr_of_mut!((*g)._unk24));
    level_load_f_sync_float(f, addr_of_mut!((*g)._unk30));
    if level_load_f_check_flags(f, 1) != 0 {
        let nv = (*g).num_vertices;
        (*g).vertices = at((*level).vertex_pool, s3d_vertex_cursor);
        s3d_vertex_cursor = s3d_vertex_cursor.wrapping_add(nv);
        (*g).faces = at((*level).face_pool, s3d_face_cursor);
        s3d_face_cursor = s3d_face_cursor.wrapping_add((*g).num_faces);
        (*g).normals = at((*level).normal_pool, s3d_normal_cursor);
        s3d_normal_cursor = s3d_normal_cursor.wrapping_add(nv);
        (*g).uvs = at((*level).uv_pool, s3d_uv_cursor);
        s3d_uv_cursor = s3d_uv_cursor.wrapping_add(nv);
        (*g)._unk18 = at((*level).short_pool, s3d_short_cursor);
        s3d_short_cursor = s3d_short_cursor.wrapping_add(nv);
        (*g)._unk4c = if (*g)._unk50 != 0 {
            level_load_r_pool_alloc((*g)._unk50.wrapping_mul(4) as u32) as *mut i32
        } else {
            null_mut()
        };
    }
    if (*g).num_vertices > 0 {
        level_load_f_sync_vector_array(f, (*g).vertices, (*g).num_vertices);
        level_load_f_sync_vector_array(f, (*g).normals, (*g).num_vertices);
        level_load_f_sync_pair_array(f, (*g).uvs, (*g).num_vertices);
        level_load_f_sync_int16_array(f, (*g)._unk18, (*g).num_vertices);
    }
    rs_level_load_s3d_read_faces(f, (*g).faces, (*g).num_faces);
    if (*g)._unk50 != 0 {
        level_load_f_sync_bytes(f, (*g)._unk4c as *mut u8, (*g)._unk50.wrapping_mul(4));
    }
    if level_load_f_check_flags(f, 1) != 0 {
        let mut i = 0;
        while i < (*g).num_faces {
            let face = at((*g).faces, i);
            let a = *at((*g).vertices, (*face).v[0] as i32);
            let b = *at((*g).vertices, (*face).v[1] as i32);
            let c = *at((*g).vertices, (*face).v[2] as i32);
            level_load_r_perp(addr_of_mut!((*face).normal), &a, &b, &c);
            level_load_r_normalize(addr_of_mut!((*face).normal));
            i += 1;
        }
    }
}

/// a . b in double, the x term first, as clang adds them.
unsafe fn dot(a: *const v3, b: *const v3) -> f64 {
    w((*a).x) * w((*b).x) + w((*a).y) * w((*b).y) + w((*a).z) * w((*b).z)
}
unsafe fn len(a: *const v3) -> f32 {
    sqrt_f64(dot(a, a)) as f32
}
fn fabs(x: f64) -> f64 {
    f64::from_bits(x.to_bits() & !(1 << 63))
}

/// 0x46ebe0
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_s3d_read_meshes(level: *mut s3d_level, mesh: *mut lobj, f: *mut File) {
    count(F_READ_MESHES);
    let m = mesh;
    if level_load_f_check_flags(f, 1) != 0 {
        let mut name = MaybeUninit::<[u8; 0x20]>::uninit();
        let mut name2 = MaybeUninit::<[u8; 0x20]>::uninit();
        level_load_f_sync_string_buf(f, name.as_mut_ptr() as *mut u8, 0x20);
        level_load_f_sync_string_buf(f, name2.as_mut_ptr() as *mut u8, 0x20);
        (*m).name = level_load_r_names_add(addr_of_mut!((*level).names), name.as_ptr() as *const u8);
        (*m).mesh = at((*level).geometry, level_load_f_read_int(f));
        (*m).lightmap_boxes = null_mut();
        (*m).faces = at((*level).mesh_face_pool, s3d_mesh_face_cursor);
        s3d_mesh_face_cursor = s3d_mesh_face_cursor.wrapping_add((*(*m).mesh).num_faces);
        (*m).vertex_rgb = at((*level).byte_pool, s3d_byte_cursor);
        s3d_byte_cursor = s3d_byte_cursor.wrapping_add((*(*m).mesh).num_vertices.wrapping_mul(3));
    } else {
        level_load_f_sync_string_buf(f, (*m).name, -1);
        level_load_f_sync_string_buf(f, b"\0".as_ptr() as *mut u8, -1); // only read
        let d = ((*m).mesh as isize).wrapping_sub((*level).geometry as isize) / size_of::<s3d_geometry>() as isize;
        level_load_f_write_int(f, d as i32);
    }
    let num_faces = (*(*m).mesh).num_faces;
    rs_level_load_s3d_read_mesh_refs(f, m, (*m).faces, num_faces as u32);
    level_load_f_sync_bytes(f, (*m).vertex_rgb, (*(*m).mesh).num_vertices.wrapping_mul(3));
    if level_load_f_check_version(f, 0x10012) != 0 {
        if level_load_f_check_flags(f, 1) != 0 {
            (*m).lightmap_boxes = if lightmap((*m).faces) >= 0 {
                level_load_r_pool_alloc((num_faces as u32).wrapping_mul(size_of::<s3d_box>() as u32)) as *mut s3d_box
            } else {
                null_mut()
            };
        }
        if !(*m).lightmap_boxes.is_null() {
            rs_level_load_s3d_read_boxes(f, (*m).lightmap_boxes, num_faces as u32);
        }
    }
    level_load_f_sync_vector(f, addr_of_mut!((*m).pos));
    level_load_f_sync_matrix(f, addr_of_mut!((*m).orient));
    level_load_f_sync_vector(f, addr_of_mut!((*m).centre));
    level_load_f_sync_vector(f, addr_of_mut!((*m).bbox_min));
    level_load_f_sync_vector(f, addr_of_mut!((*m).bbox_max));

    let (r, u, fv) = (addr_of!((*m).orient.rvec), addr_of!((*m).orient.uvec), addr_of!((*m).orient.fvec));
    let eps = w(0.03f32);
    if fabs(dot(u, fv)) > eps
        || fabs(dot(r, fv)) > eps
        || fabs(dot(r, u)) > eps
        || fabs(w(len(fv)) - 1.0) > eps
        || fabs(w(len(u)) - 1.0) > eps
        || fabs(w(len(r)) - 1.0) > eps
    {
        level_load_w_printf(b"WARNING: mesh '%s' may have an invalid orientation matrix!\n\0".as_ptr(), (*m).name);
    }

    let mut layer = level_load_r_lobj_get_layer(m);
    level_load_f_sync_int(f, &mut layer);
    level_load_r_lobj_set_layer(m, layer);
    level_load_f_sync_int(f, addr_of_mut!((*m).flags) as *mut i32);
    let name = (*m).name as cstr;
    if same_n(name, b"blackpoly".as_ptr(), 9) || same_n(name, b"shackfloor-black".as_ptr(), 16) {
        (*m).flags |= 0x400000;
    }
    if same_n(name, b"sidewalk".as_ptr(), 8) || same_n(name, b"rubblepile02".as_ptr(), 12) || same_n(name, b"rubblepile01".as_ptr(), 12) {
        (*m).flags = ((*m).flags & !0x400) | 0x200000;
    }
    if same_n(name, b"s1-sewercanal".as_ptr(), 7) || same_n(name, b"mosaic0".as_ptr(), 7) {
        (*m).flags |= 0x100000;
    }
    if level_load_r_gr_mode() == 0x67 && same_n(name, b"Stalag-Small".as_ptr(), 12) {
        (*m).flags |= 0x800000;
    }
    if s3d_version_flag != 0 && same_n(name, b"Ocean".as_ptr(), 5) {
        (*m).flags |= 0x1000000;
    }

    let num_faces = (*(*m).mesh).num_faces;
    let mut untextured = true;
    let mut i = 0;
    while i < num_faces && untextured {
        if (*at((*m).faces, i)).texture > 0 {
            untextured = false;
        }
        i += 1;
    }
    if untextured {
        (*m).flags |= 0x8000;
    } else {
        (*m).flags &= !0x8000;
    }
    (*m).flags &= !0x6000;
    if level_load_f_check_flags(f, 1) != 0 {
        if (*m).flags & 1 != 0 {
            clear_lightmaps(m);
        }
        if S3d_load_lightmaps == 0 {
            clear_lightmaps(m);
        }
    }
}
/// The signed 24-bit field.
#[inline(always)]
unsafe fn lightmap(r: *const lobj_face) -> i32 {
    (((*r).bits << 8) as i32) >> 8
}
unsafe fn clear_lightmaps(m: *mut lobj) {
    let mut i = 0;
    while i < (*(*m).mesh).num_faces {
        (*at((*m).faces, i)).bits |= 0xff_ffff;
        i += 1;
    }
}

/// 0x46f100
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_s3d_load_lightmap(level: *mut s3d_level, f: *mut File) {
    count(F_LOAD_LIGHTMAP);
    let l = level;
    if (*l).num_lightmaps == 0 {
        (*l).lightmap_bms = null_mut();
        return;
    }
    (*l).lightmap_bms = at((*l).int_pool, s3d_int_cursor);
    s3d_int_cursor = s3d_int_cursor.wrapping_add((*l).num_lightmaps);
    let buf = addr_of_mut!(s3d_lightmap_buffer) as *mut u8;
    let mut i = 0;
    while i < (*l).num_lightmaps {
        let wd = level_load_f_read_int16(f) as i32;
        let h = level_load_f_read_int16(f) as i32;
        let size = wd.wrapping_mul(h).wrapping_mul(2);
        if S3d_load_lightmaps != 0 {
            if size > 0x20000 {
                level_load_r_error(0xa7b, b"Lightmap too big to be loaded!\0".as_ptr());
            }
            level_load_f_read(f, buf, size);
            *at((*l).lightmap_bms, i) = level_load_w_bm_create(5, wd, h, buf, null_mut(), -1);
            level_load_w_gr_page_in(*at((*l).lightmap_bms, i), 1);
        } else {
            level_load_f_seek(f, size, 1);
            *at((*l).lightmap_bms, i) = -1;
        }
        i += 1;
    }
    s3d_lightmaps_loaded = (S3d_load_lightmaps != 0) as u8;
}

/// 0x46f210
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_s3d_read_vertex_set(level: *mut s3d_level, rec: *mut s3d_vertex_set, f: *mut File) {
    count(F_READ_VERTEX_SET);
    level_load_f_sync_int(f, addr_of_mut!((*rec).count));
    level_load_f_sync_int(f, addr_of_mut!((*rec)._unk04));
    let b = addr_of_mut!((*rec)._unk08) as *mut u8;
    level_load_f_sync_uint8(f, b);
    level_load_f_sync_uint8(f, b.add(1));
    level_load_f_sync_uint8(f, b.add(2));
    level_load_f_sync_uint8(f, b.add(3));
    if level_load_f_check_flags(f, 1) != 0 {
        (*rec).verts = at((*level).vertex_pool, s3d_vertex_cursor);
        s3d_vertex_cursor = s3d_vertex_cursor.wrapping_add((*rec).count);
    }
    level_load_f_sync_vector_array(f, (*rec).verts, (*rec).count);
}

/// 0x46f2c0
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_s3d_read_navpoint(level: *mut s3d_level, np: *mut s3d_navpoint, f: *mut File) {
    count(F_READ_NAVPOINT);
    sync_name(level, addr_of_mut!((*np).name), f);
    let mut q = quat([0.0; 4]);
    if level_load_f_check_flags(f, 1) != 0 {
        level_load_f_read_quaternion(f, &mut q);
        level_load_r_quat_to_matrix(&q, addr_of_mut!((*np).orient));
    } else {
        level_load_r_quat_from_matrix(&mut q, addr_of!((*np).orient));
        level_load_f_write_quaternion(f, &q);
    }
    level_load_f_sync_vector(f, addr_of_mut!((*np).pos));
}

/// 0x46f3a0
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_s3d_read_named_path(level: *mut s3d_level, rec: *mut s3d_named_path, f: *mut File) {
    count(F_READ_NAMED_PATH);
    sync_name(level, addr_of_mut!((*rec).name), f);
    level_load_f_sync_int(f, addr_of_mut!((*rec)._unk04));
    level_load_f_sync_int(f, addr_of_mut!((*rec).count));
    if level_load_f_check_flags(f, 1) != 0 {
        (*rec).points = at((*level).vertex_pool, s3d_vertex_cursor);
        s3d_vertex_cursor = s3d_vertex_cursor.wrapping_add((*rec).count);
    }
    level_load_f_sync_vector_array(f, (*rec).points, (*rec).count);
}

/// 0x46f460 (the type through a local in the C++: the same field)
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_s3d_read_light(rec: *mut s3d_light, f: *mut File) {
    count(F_READ_LIGHT);
    level_load_f_sync_int(f, addr_of_mut!((*rec).ty));
    level_load_f_sync_quaternion(f, addr_of_mut!((*rec).orient));
    level_load_f_sync_vector(f, addr_of_mut!((*rec).pos));
    level_load_f_sync_float(f, addr_of_mut!((*rec).r));
    level_load_f_sync_float(f, addr_of_mut!((*rec).g));
    level_load_f_sync_float(f, addr_of_mut!((*rec).b));
    level_load_f_sync_float(f, addr_of_mut!((*rec).intensity));
    level_load_f_sync_float(f, addr_of_mut!((*rec)._unk30));
    level_load_f_sync_float(f, addr_of_mut!((*rec)._unk34));
    level_load_f_sync_float(f, addr_of_mut!((*rec).range_a));
    level_load_f_sync_float(f, addr_of_mut!((*rec).range_b));
    level_load_f_sync_int(f, addr_of_mut!((*rec).flags));
    level_load_f_sync_float(f, addr_of_mut!((*rec)._unk44));
    level_load_f_sync_int(f, addr_of_mut!((*rec).texture));
}

/// 0x46f560
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_s3d_read_vis_set(level: *mut s3d_level, rec: *mut s3d_vis_set, f: *mut File) {
    count(F_READ_VIS_SET);
    sync_name(level, addr_of_mut!((*rec).name) as *mut *mut u8, f);
    let mut cnt = if level_load_f_check_flags(f, 1) == 0 { (*rec).count as i32 } else { 0 };
    level_load_f_sync_int(f, &mut cnt);
    let mut i = 0;
    if level_load_f_check_flags(f, 1) != 0 {
        (*rec).count = cnt as u16;
        (*rec).indices = at((*level).int_pool, s3d_int_cursor);
        s3d_int_cursor = s3d_int_cursor.wrapping_add((*rec).count as i32);
        while i < (*rec).count as i32 {
            *at((*rec).indices, i) = level_load_f_read_int(f);
            i += 1;
        }
    } else {
        while i < (*rec).count as i32 {
            level_load_f_write_int(f, *at((*rec).indices, i));
            i += 1;
        }
    }
}

/// 0x46f660
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_s3d_read_texture_names(level: *mut s3d_level, f: *mut File) {
    count(F_READ_TEXTURE_NAMES);
    level_load_f_sync_int(f, addr_of_mut!((*level).texture_names_size));
    if level_load_f_check_flags(f, 1) != 0 {
        (*level).texture_bms = at((*level).int_pool, s3d_int_cursor);
        s3d_int_cursor = s3d_int_cursor.wrapping_add((*level).num_textures);
        level_load_f_sync_bytes(f, (*level).texture_names, (*level).texture_names_size);
    }
}

/// 0x46f6d0
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_s3d_read_header(level: *mut s3d_level, f: *mut File) -> bool {
    count(F_READ_HEADER);
    let l = level;
    level_load_f_sync_int(f, addr_of_mut!((*l).version));
    level_load_f_set_version(f, (*l).version);
    let fields = [
        addr_of_mut!((*l).num_geometry),
        addr_of_mut!((*l).num_meshes),
        addr_of_mut!((*l).num_navpoints),
        addr_of_mut!((*l).num_vertex_sets),
        addr_of_mut!((*l).num_named_paths),
        addr_of_mut!((*l).num_lights),
        addr_of_mut!((*l).num_vis_sets),
        addr_of_mut!((*l).num_door_records),
        addr_of_mut!((*l).num_lightmaps),
        addr_of_mut!((*l).num_textures),
        addr_of_mut!((*l).num_textured),
        addr_of_mut!((*l).num_pool_faces),
        addr_of_mut!((*l).num_pool_mesh_faces),
        addr_of_mut!((*l).num_pool_normals),
        addr_of_mut!((*l).num_pool_vertices),
        addr_of_mut!((*l).num_pool_ints),
        addr_of_mut!((*l).num_pool_bytes),
        addr_of_mut!((*l).texture_names_size),
        addr_of_mut!((*l).num_color_records),
    ];
    for p in fields {
        level_load_f_sync_int(f, p);
    }
    level_load_f_sync_float(f, addr_of_mut!((*l).ambient.x));
    level_load_f_sync_float(f, addr_of_mut!((*l).ambient.y));
    level_load_f_sync_float(f, addr_of_mut!((*l).ambient.z));
    level_load_f_error(f) == 0
}

/// 0x46f870
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_s3d_mark_alpha_meshes(level: *mut s3d_level) {
    count(F_MARK_ALPHA);
    let mut i = 0;
    while i < (*level).num_meshes {
        let m = at((*level).meshes, i);
        let mut alpha = false;
        let n = (*(*m).mesh).num_faces;
        let mut j = 0;
        while j < n {
            let face = at((*(*m).mesh).faces, j);
            let tex = (*at((*m).faces, j)).texture as i32;
            if tex != 0 && level_load_r_bm_has_alpha(*at((*level).texture_bms, tex - 1)) != 0 {
                (*face).flags |= 0x20;
                alpha = true;
            }
            j += 1;
        }
        if alpha {
            (*m).flags |= 0x10;
        }
        i += 1;
    }
}

/// 0x46f930
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_s3d_load_textures(level: *mut s3d_level) {
    count(F_LOAD_TEXTURES);
    let mut name = (*level).texture_names;
    let mut i = 0;
    while i < (*level).num_textures {
        *at((*level).texture_bms, i) = level_load_w_bm_load(name, path_maps_levels, -1);
        level_load_w_progress_update(0);
        name = name.add(strlen(name) + 1);
        i += 1;
    }
}

/// 0x46f990. `new s3d_geometry[n]` keeps its count in 8 bytes before the array (the type has a destructor); the
/// others have none. The out-of-line constructors (s3d_geom_block, lobj, GameTimer) are the C++'s.
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_s3d_alloc_level_arrays(level: *mut s3d_level) {
    count(F_ALLOC);
    let l = level;
    addr_of_mut!(level_mempool.offset).write(0);
    level_load_r_set_pool(1);
    macro_rules! pool_array {
        ($p:ident, $n:ident) => {
            (*l).$p = null_mut();
            if (*l).$n > 0 {
                (*l).$p = new_array((*l).$n);
            }
        };
    }
    (*l).texture_names = null_mut();
    if (*l).num_textures > 0 {
        (*l).texture_names = new_array((*l).texture_names_size);
    }
    (*l).geometry = null_mut();
    let n = (*l).num_geometry;
    if n > 0 {
        let p = level_load_h_new_array(bytes_of::<s3d_geometry>(n) + 8);
        (p as *mut u64).write(n as u64);
        let g = p.add(8) as *mut s3d_geometry;
        let mut i = 0;
        while i < n {
            level_load_r_geom_block_ctor(addr_of_mut!((*at(g, i)).block));
            i += 1;
        }
        (*l).geometry = g;
    }
    (*l).meshes = null_mut();
    let n = (*l).num_meshes;
    if n > 0 {
        let m: *mut lobj = new_array(n);
        let mut i = 0;
        while i < n {
            level_load_r_lobj_ctor(at(m, i));
            i += 1;
        }
        (*l).meshes = m;
    }
    pool_array!(navpoints, num_navpoints);
    pool_array!(vertex_sets, num_vertex_sets);
    pool_array!(named_paths, num_named_paths);
    pool_array!(lights, num_lights);
    pool_array!(vis_sets, num_vis_sets);
    pool_array!(color_records, num_color_records);
    pool_array!(textured, num_textured);
    let mut i = 0;
    while i < (*l).num_textured {
        (*at((*l).textured, i)).weights = null_mut();
        i += 1;
    }
    (*l).door_records = null_mut();
    (*l).door_names = null_mut();
    let n = (*l).num_door_records;
    if n > 0 {
        let d: *mut door_info = new_array(n);
        let mut i = 0;
        while i < n {
            level_load_r_timer_ctor(addr_of_mut!((*at(d, i)).timer));
            i += 1;
        }
        (*l).door_records = d;
        (*l).door_names = new_array((*l).num_door_records);
    }
    pool_array!(face_pool, num_pool_faces);
    pool_array!(mesh_face_pool, num_pool_mesh_faces);
    (*l).byte_pool = null_mut();
    (*l).vertex_pool = null_mut();
    (*l).normal_pool = null_mut();
    (*l).uv_pool = null_mut();
    (*l).short_pool = null_mut();
    if (*l).num_pool_vertices > 0 {
        (*l).vertex_pool = new_array((*l).num_pool_vertices);
    }
    if (*l).num_pool_normals > 0 {
        (*l).normal_pool = new_array((*l).num_pool_normals);
        (*l).uv_pool = new_array((*l).num_pool_normals);
        (*l).short_pool = new_array((*l).num_pool_normals);
    }
    if (*l).num_pool_bytes != 0 {
        (*l).byte_pool = new_array((*l).num_pool_bytes);
    }
    pool_array!(int_pool, num_pool_ints);
    s3d_vertex_cursor = 0;
    s3d_face_cursor = 0;
    s3d_mesh_face_cursor = 0;
    s3d_int_cursor = 0;
    s3d_normal_cursor = 0;
    s3d_cursor_22c4384 = 0;
    s3d_cursor_22e4414 = 0;
    s3d_cursor_22e43b4 = 0;
    s3d_uv_cursor = 0;
    s3d_byte_cursor = 0;
    s3d_short_cursor = 0;
    level_load_r_set_pool(0);
}

/// 0x46fdc0
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_level_free_s3d(level: *mut s3d_level) {
    count(F_LEVEL_FREE);
    let l = level;
    let vb = addr_of_mut!(level_vis_base);
    if level_vis_base_built != 0 && (*vb).count != 0 {
        level_load_h_delete((*vb).indices as *mut u8);
        (*vb).indices = null_mut();
        level_vis_base_built = 0;
    }
    level_load_h_names_release(addr_of_mut!((*l).names));
    if !(*l).texture_bms.is_null() {
        let mut i = 0;
        while i < (*l).num_lights {
            let tex = (*at((*l).lights, i)).texture;
            if tex >= 0 {
                let mut data = null_mut();
                let mut pal = null_mut();
                let bm = *at((*l).texture_bms, tex);
                level_load_w_bm_get_data(bm, &mut data, &mut pal);
                if !data.is_null() {
                    level_load_w_bm_unlock(bm);
                }
            }
            i += 1;
        }
    }
    if S3d_load_lightmaps != 0 {
        let mut i = 0;
        while i < (*l).num_lightmaps {
            let p = at((*l).lightmap_bms, i);
            if *p != -1 {
                level_load_w_bm_release(*p);
            }
            *p = -1;
            i += 1;
        }
    }
    (*l).num_lightmaps = 0;
    (*l).num_textures = 0;
    (*l).num_textured = 0;
    (*l).textured = null_mut();
    (*l).num_geometry = 0;
    (*l).num_meshes = 0;
    (*l).navpoints = null_mut();
    (*l).num_vertex_sets = 0;
    (*l).num_named_paths = 0;
    (*l).num_lights = 0;
    (*l).num_vis_sets = 0;
    (*l).face_pool = null_mut();
    (*l).vertex_pool = null_mut();
    (*l).int_pool = null_mut();
    (*l).normal_pool = null_mut();
    (*l).color_records = null_mut();
    (*l).mesh_face_pool = null_mut();
    (*l).num_pool_mesh_faces = 0;
    (*l).num_door_records = 0;
    (*l).flags = 0;
}

/// 0x46fef0
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_level_page_in_textures() {
    count(F_PAGE_IN);
    let l = addr_of_mut!(level_s3d);
    let start_mem = addr_of!(mem_bytes_allocated).read_volatile();
    let mut i = 0;
    while i < (*l).num_textures {
        level_load_w_gr_page_in(*at((*l).texture_bms, i), 0);
        level_load_w_progress_update(0);
        i += 1;
    }
    level_texture_mem = level_texture_mem.wrapping_add(addr_of!(mem_bytes_allocated).read_volatile().wrapping_sub(start_mem));
    (*l).flags |= 2;
}

/// 0x46ff50
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_s3d_read_face(f: *mut File, face: *mut s3d_face) -> i32 {
    count(F_READ_FACE);
    level_load_f_sync_uint16(f, addr_of_mut!((*face).flags));
    let v = addr_of_mut!((*face).v) as *mut u16;
    level_load_f_sync_uint16(f, v);
    level_load_f_sync_uint16(f, v.add(1));
    level_load_f_sync_uint16(f, v.add(2));
    level_load_f_sync_vector(f, addr_of_mut!((*face).normal));
    level_load_f_error(f)
}
/// 0x46ffa0
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_s3d_read_faces(f: *mut File, faces: *mut s3d_face, n: i32) -> i32 {
    count(F_READ_FACES);
    let mut i = 0;
    while i < n {
        let err = rs_level_load_s3d_read_face(f, at(faces, i));
        if err != 0 {
            return err;
        }
        i += 1;
    }
    0
}

/// 0x46ffe0
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_s3d_read_mesh_ref(f: *mut File, mesh: *mut lobj, r: *mut lobj_face) -> i32 {
    count(F_READ_MESH_REF);
    let mut mins = [0f32; 3];
    let mut maxs = [0f32; 3];
    let mut lm = 0i32;
    let mut hi = 0i16;
    if level_load_f_get_version(f) < 0x10012 {
        for p in mins.iter_mut() {
            level_load_f_sync_float(f, p);
        }
        for p in maxs.iter_mut() {
            level_load_f_sync_float(f, p);
        }
    }
    level_load_f_sync_uint16(f, addr_of_mut!((*r).texture));
    if level_load_f_check_flags(f, 1) == 0 {
        hi = ((*r).bits as i32 >> 24) as i16;
        lm = lightmap(r);
        level_load_f_sync_int(f, &mut lm);
        level_load_f_sync_int16(f, &mut hi);
    } else {
        level_load_f_sync_int(f, &mut lm);
        level_load_f_sync_int16(f, &mut hi);
        (*r).bits = (lm as u32 & 0xff_ffff) | ((hi as u8 as u32) << 24);
    }
    if level_load_f_get_version(f) < 0x10012 && lightmap(r) >= 0 {
        if (*mesh).lightmap_boxes.is_null() {
            let n = (*(*mesh).mesh).num_faces as u32;
            (*mesh).lightmap_boxes = level_load_r_pool_alloc(n.wrapping_mul(size_of::<s3d_box>() as u32)) as *mut s3d_box;
        }
        let i = (r as isize).wrapping_sub((*mesh).faces as isize) / size_of::<lobj_face>() as isize;
        let b = (*mesh).lightmap_boxes.wrapping_offset(i) as *mut [f32; 3];
        *b = mins;
        *b.add(1) = maxs;
    }
    level_load_f_error(f)
}
/// 0x470150
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_s3d_read_mesh_refs(f: *mut File, mesh: *mut lobj, refs: *mut lobj_face, n: u32) -> i32 {
    count(F_READ_MESH_REFS);
    let mut i = 0u32;
    while i < n {
        let err = rs_level_load_s3d_read_mesh_ref(f, mesh, refs.wrapping_add(i as usize));
        if err != 0 {
            return err;
        }
        i += 1;
    }
    0
}

/// 0x470190
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_s3d_read_box(f: *mut File, b: *mut s3d_box) -> i32 {
    count(F_READ_BOX);
    let p = b as *mut f32;
    let mut i = 0;
    while i < 6 {
        level_load_f_sync_float(f, p.add(i));
        i += 1;
    }
    level_load_f_error(f)
}
/// 0x4701e0
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_s3d_read_boxes(f: *mut File, boxes: *mut s3d_box, n: u32) -> i32 {
    count(F_READ_BOXES);
    let mut i = 0u32;
    while i < n {
        let err = rs_level_load_s3d_read_box(f, boxes.wrapping_add(i as usize));
        if err != 0 {
            return err;
        }
        i += 1;
    }
    0
}

unsafe fn door_clear3(p: *mut [f32; 3]) {
    count(F_DOOR_CLEAR3);
    *p = [0.0; 3];
}

/// 0x470220. Returns -1 without a file error and 0 with one, the opposite of the other readers.
/// Settled (notes): the original clears bits 0, 1 and 3 of `state` and keeps the rest of a never-written word of the
/// level pool; the Rust and the settled C++ store 0, which is what a first load finds there.
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_s3d_read_door(_level: *mut s3d_level, f: *mut File, door: *mut door_info) -> i32 {
    count(F_READ_DOOR);
    let d = door;
    (*d).lobj_index = level_load_f_read_int(f);
    (*d).named_path = level_load_f_read_int16(f);
    (*d)._unk06 = level_load_f_read_int16(f);
    (*d)._unk08 = level_load_f_read_float(f);
    level_load_f_read_vector(f, addr_of_mut!((*d).closed_pos));
    level_load_f_read_quaternion(f, addr_of_mut!((*d).closed_orient));
    level_load_f_read_vector(f, addr_of_mut!((*d).open_pos));
    level_load_f_read_quaternion(f, addr_of_mut!((*d).open_orient));
    level_load_r_timer_invalidate(addr_of_mut!((*d).timer));
    (*d).lock = 0.0;
    (*d)._unk5c = 0;
    (*d).state = 0;
    door_clear3(addr_of_mut!((*d)._unk48));
    for s in [addr_of_mut!((*d).open_sound), addr_of_mut!((*d).close_sound)] {
        (*s).name = null();
        (*s).handle = -1;
        (*s).params = [0; 3];
    }
    if level_load_f_error(f) != 0 {
        0
    } else {
        -1
    }
}

/// float_min(float_max(x, 0), hi)
fn clamp(x: f32, hi: f32) -> f32 {
    let m = if x > 0.0 { x } else { 0.0 };
    if m < hi {
        m
    } else {
        hi
    }
}
/// 0x470300 (the third clamp reads green and stores blue: the original's; the second one's result is replaced)
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_s3d_read_color_record(f: *mut File, rec: *mut s3d_color_record) {
    count(F_READ_COLOR);
    level_load_f_sync_float(f, addr_of_mut!((*rec).r));
    level_load_f_sync_float(f, addr_of_mut!((*rec).g));
    level_load_f_sync_float(f, addr_of_mut!((*rec).b));
    level_load_f_sync_int(f, addr_of_mut!((*rec)._unk0c));
    (*rec).r = clamp((*rec).r, 1.0);
    (*rec).b = clamp((*rec).g, 0.998);
}

/// 0x470410
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_s3d_read_textured_record(f: *mut File, rec: *mut s3d_textured_record) -> i32 {
    count(F_READ_TEXTURED);
    level_load_f_sync_int(f, addr_of_mut!((*rec).lobj));
    level_load_f_sync_float(f, addr_of_mut!((*rec).scale_x));
    level_load_f_sync_float(f, addr_of_mut!((*rec).scale_z));
    level_load_f_sync_float(f, addr_of_mut!((*rec).amplitude));
    level_load_f_sync_float(f, addr_of_mut!((*rec).period));
    if level_load_f_check_flags(f, 1) != 0 {
        let mut buf = MaybeUninit::<[u8; 0xdc]>::uninit();
        let name = buf.as_mut_ptr() as *mut u8;
        level_load_f_read_string_buf(f, name, 0xdb);
        (*rec).bm = if *name != 0 { level_load_w_bm_load(name, -1, -1) } else { -1 };
    } else if (*rec).bm != -1 {
        level_load_f_write_string(f, level_load_r_bm_get_filename((*rec).bm), -1);
    } else {
        level_load_f_write_string(f, b"\0".as_ptr(), -1);
    }
    level_load_f_sync_uint(f, addr_of_mut!((*rec).num_weights));
    if level_load_f_check_flags(f, 1) != 0 {
        (*rec).weights = level_load_h_new_array((*rec).num_weights as usize * 4) as *mut f32;
        if (*rec).weights.is_null() {
            return -1;
        }
    }
    let mut i = 0u32;
    while i < (*rec).num_weights {
        level_load_f_sync_float(f, (*rec).weights.add(i as usize));
        i += 1;
    }
    if level_load_f_error(f) != 0 {
        -1
    } else {
        0
    }
}
/// 0x470560
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_s3d_read_textured_records(f: *mut File, recs: *mut s3d_textured_record, n: u32) -> i32 {
    count(F_READ_TEXTURED_S);
    let mut i = 0u32;
    while i < n {
        if rs_level_load_s3d_read_textured_record(f, recs.wrapping_add(i as usize)) != 0 {
            return -1;
        }
        i += 1;
    }
    if level_load_f_error(f) != 0 {
        -1
    } else {
        0
    }
}

// ---- The alternate texture sets (alt_textures.tbl) -------------------------------------------------------------------------
const END: cstr = b"#End\0".as_ptr();
const BASE: cstr = b"$Base:\0".as_ptr();
const TEXTURES: cstr = b"+Textures:\0".as_ptr();

/// The end of one set's texture list.
unsafe fn set_done(tf: *mut TextFile) -> bool {
    level_load_t_peek(tf, END) != 0
        || level_load_t_at_end(tf) != 0
        || level_load_t_peek(tf, BASE) != 0
        || level_load_t_peek(tf, TEXTURES) != 0
}

/// 0x4aac10; `tf` is the glue's TextFile local.
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_alt_textures_parse_table(tf: *mut TextFile) {
    count(F_ALT_PARSE);
    let counts = addr_of_mut!(alt_texture_counts) as *mut i32;
    let lists = addr_of_mut!(alt_texture_lists) as *mut *mut alt_texture_set;
    let bases = addr_of_mut!(alt_texture_bases) as *mut [u8; 0x21];
    core::ptr::write_bytes(counts, 0, 256);
    core::ptr::write_bytes(lists, 0, 256);
    let mut i = 0;
    while i < 256 {
        *(bases.add(i) as *mut u8) = 0;
        i += 1;
    }
    if level_load_t_open(tf, b"alt_textures.tbl\0".as_ptr()) != 0 {
        return;
    }
    let mut skip = MaybeUninit::<[u8; 0x100]>::uninit();
    let skip = skip.as_mut_ptr() as *mut u8;
    let mut texture = MaybeUninit::<[u8; 0x2c]>::uninit();
    let texture = texture.as_mut_ptr() as *mut u8;
    let mut pos = TextFilePosition { line: 0, cursor: null_mut() };
    num_alt_texture_bases = 0;
    loop {
        if level_load_t_accept(tf, END) != 0 {
            level_load_t_close(tf);
            break;
        }
        if level_load_t_at_end(tf) != 0 || num_alt_texture_bases >= 256 {
            level_load_t_close(tf);
            break;
        }
        level_load_t_expect(tf, BASE);
        // 0x28 for a 0x21-byte name: a longer one runs into the next base's (the original's, D5207).
        level_load_t_parse_string(tf, bases.offset(num_alt_texture_bases as isize) as *mut u8, 0x28);
        let mut n = 0i32;
        level_load_t_get_position(tf, &mut pos);
        while level_load_t_accept(tf, END) == 0 && level_load_t_at_end(tf) == 0 && level_load_t_accept(tf, BASE) == 0 {
            n += 1;
            level_load_t_expect(tf, TEXTURES);
            level_load_t_parse_string(tf, skip, 0xff);
            while !set_done(tf) {
                level_load_t_parse_string(tf, skip, 0xff);
            }
        }
        level_load_t_set_position(tf, &mut pos);

        if n > 0 {
            let a = level_load_h_new(n as usize * size_of::<alt_texture_set>()) as *mut alt_texture_set;
            let base = num_alt_texture_bases as isize;
            *lists.offset(base) = a;
            *counts.offset(base) = n;
            let mut j = 0;
            while j < n {
                level_load_t_expect(tf, TEXTURES);
                let e = a.offset(j as isize);
                level_load_t_parse_string(tf, addr_of_mut!((*e).name) as *mut u8, 0x28);
                (*e).count = 0;
                while !set_done(tf) {
                    level_load_t_parse_string(tf, texture, 0x29);
                    let k = (*e).count as usize;
                    (addr_of_mut!((*e).bitmaps) as *mut i32).add(k).write(-1);
                    strcpy((addr_of_mut!((*e).names) as *mut [u8; 0x29]).add(k) as *mut u8, texture);
                    (*e).count = (*e).count.wrapping_add(1);
                }
                j += 1;
            }
        }
        num_alt_texture_bases += 1;
    }
}

/// 0x4aafb0
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_alt_textures_free() {
    count(F_ALT_FREE);
    let lists = addr_of_mut!(alt_texture_lists) as *mut *mut alt_texture_set;
    let mut i = 0;
    while i < num_alt_texture_bases {
        let p = lists.offset(i as isize);
        if !(*p).is_null() {
            level_load_h_delete(*p as *mut u8);
            *p = null_mut();
        }
        i += 1;
    }
}

unsafe fn base_is(i: i32, base: cstr) -> bool {
    same((addr_of!(alt_texture_bases) as *const [u8; 0x21]).offset(i as isize) as cstr, base)
}
/// 0x4aaff0
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_alt_textures_find(base: cstr, cnt: *mut i32) -> *mut alt_texture_set {
    count(F_ALT_FIND);
    let mut i = 0;
    while i < num_alt_texture_bases {
        if base_is(i, base) {
            *cnt = *(addr_of!(alt_texture_counts) as *const i32).offset(i as isize);
            return *(addr_of!(alt_texture_lists) as *const *mut alt_texture_set).offset(i as isize);
        }
        i += 1;
    }
    *cnt = 0;
    null_mut()
}
/// 0x4ab050
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_alt_textures_find_entry(base: cstr, name: cstr) -> *mut alt_texture_set {
    count(F_ALT_FIND_ENTRY);
    let mut i = 0;
    while i < num_alt_texture_bases {
        if base_is(i, base) {
            let n = *(addr_of!(alt_texture_counts) as *const i32).offset(i as isize);
            let a = *(addr_of!(alt_texture_lists) as *const *mut alt_texture_set).offset(i as isize);
            let mut j = 0;
            while j < n {
                let e = a.offset(j as isize);
                if same(addr_of!((*e).name) as cstr, name) {
                    return e;
                }
                j += 1;
            }
        }
        i += 1;
    }
    null_mut()
}

// ---- The frame unit --------------------------------------------------------------------------------------------------------
const GF_MULTIPLAYER: i32 = 0x2;
const GF_PAUSED: i32 = 0x4;
const GF_SCREENSHOT: i32 = 0x40;
const GF_NO_FLIP: i32 = 0x8000;
const GF_NO_INPUT: i32 = 0x10000;
const STATE_QUIT: i32 = 3;
const STATE_GAME: i32 = 4;
const MP_TYPE_PLAYING: i32 = 10;
const KEY_LAPOSTRO: i32 = 0x29;
const KEY_SYSRQ: i32 = 0xb7;
const KEY_SHIFTED_ESC: i32 = 0x1001;
const KEY_DEBUGGED: i32 = 0x8000;
const KEY_DEBUGGED_BACKSPACE: i32 = 0x800e;

/// game_flags is read again after every world call, which can change it.
#[inline(always)]
unsafe fn flags() -> i32 {
    addr_of!(game_flags).read_volatile()
}
#[inline(always)]
unsafe fn on(p: *const u8) -> bool {
    p.read_volatile() != 0
}

/// 0x4f13e0, a bare ret (D3102)
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_screenshot_debug_hook(_message: cstr) {
    count(F_SCREENSHOT_HOOK);
}

/// 0x4324f0, with K193 ScreenshotNumbers (the fixed build numbers by the largest N of the files named screenN).
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_screenshot_save() {
    count(F_SCREENSHOT);
    let targa = on(addr_of!(Print_screen_as_targa));
    let mut head = MaybeUninit::<file_find_node>::uninit();
    let list = head.as_mut_ptr();
    let pattern: cstr = if targa { b"screen*.tga\0".as_ptr() } else { b"screen*.jpg\0".as_ptr() };
    level_load_w_file_find_files(list, path_root, pattern, 1, null_mut());
    let mut n = 0i32;
    if (*list).next == list {
        level_load_w_printf(b"EMPTY\n\0".as_ptr(), null());
    } else {
        level_load_w_printf(b"NOT_EMPTY\n\0".as_ptr(), null());
        let mut node = (*list).next;
        while node != list {
            let p = (addr_of!((*node).name) as cstr).add(6);
            let mut q = p;
            let mut v = 0i32;
            while *q >= b'0' && *q <= b'9' && v < 100000000 {
                v = v * 10 + (*q - b'0') as i32;
                q = q.add(1);
            }
            if q > p && *q == 0 && v + 1 > n {
                n = v + 1;
            }
            node = (*node).next;
        }
    }
    let mut name = [0u8; 256];
    let mut path = [0u8; 260];
    let mut message = [0u8; 600];
    Out(name.as_mut_ptr()).s(b"screen").d(n, 3).end();
    level_load_r_make_path(path_root, name.as_ptr(), path.as_mut_ptr());
    let ext: &[u8] = if targa { b".tga\n" } else { b".jpg\n" };
    Out(message.as_mut_ptr()).s(b"Screenshot written to ").z(path.as_ptr()).s(ext).end();
    level_load_w_gr_screenshot(path.as_ptr(), !targa as i32, path_root);
    rs_level_load_screenshot_debug_hook(message.as_ptr());
}

/// The type of mp_local_player when it is the host (`mp_local_player && (mp_local_player->flags & 1)`).
unsafe fn host_type() -> Option<i32> {
    let (mut f, mut t) = (0u32, 0i32);
    if level_load_r_mp_local(&mut f, &mut t) != 0 && f & 1 != 0 {
        Some(t)
    } else {
        None
    }
}
unsafe fn broadcast_pause() {
    if flags() & GF_MULTIPLAYER != 0 && host_type() == Some(MP_TYPE_PLAYING) {
        level_load_w_multi_set_netgame_state(1);
    }
}

/// 0x432660
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_game_pause(a: i32, b: i32) {
    count(F_PAUSE);
    if rs_level_load_game_is_paused() {
        return;
    }
    rs_level_load_game_pause_count_inc();
    level_load_w_increase_animation_pause_counter();
    level_load_w_snd_pause_all(a, b);
    game_flags = flags() | GF_PAUSED;
    broadcast_pause();
}
/// 0x4326c0
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_game_unpause() {
    count(F_UNPAUSE);
    if !rs_level_load_game_is_paused() {
        return;
    }
    rs_level_load_game_pause_count_dec();
    level_load_w_decrease_animation_pause_counter();
    level_load_w_snd_unpause_all();
    game_flags = flags() & !GF_PAUSED;
    broadcast_pause();
}

/// 0x432710
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_PollInputEvents() -> i32 {
    count(F_POLL);
    if level_load_w_os_foreground() == 0 {
        rs_level_load_game_pause_count_inc();
        while level_load_w_os_foreground() == 0 {
            level_load_w_os_poll();
            level_load_w_timer_wait(100);
        }
        level_load_w_gr_set_alpha_test(1);
        rs_level_load_game_pause_count_dec();
    }

    let key = level_load_w_key_inkey();
    if addr_of!(gameplay_no_render_60a630).read_volatile() != 1 {
        if level_load_w_key_get_press_count(KEY_LAPOSTRO) > 0 {
            input_debug_key_seen = 1;
        }
        if on(addr_of!(input_debug_key_seen))
            && ((key != 0 && key & !KEY_DEBUGGED != KEY_LAPOSTRO)
                || level_load_w_mouse_was_pressed(0) != 0
                || level_load_w_mouse_was_pressed(1) != 0
                || level_load_w_mouse_was_pressed(2) != 0)
        {
            input_debug_key_used = 1;
        }
    }
    match key {
        KEY_SYSRQ => game_flags = flags() | GF_SCREENSHOT,
        KEY_SHIFTED_ESC => {
            if flags() & GF_MULTIPLAYER != 0 {
                if !rs_level_load_game_is_paused() {
                    level_load_w_mp_player_disconnected(if host_type().is_some() { 2 } else { 0 }, 1);
                }
            } else {
                level_load_w_gameseq_set_state(STATE_QUIT);
            }
        }
        KEY_DEBUGGED_BACKSPACE => level_load_w_key_flush(),
        _ => return key,
    }
    0
}

/// 0x432860
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_ui_poll_and_process(key_handler: *const u8, process_ui: bool) -> i32 {
    count(F_UI_POLL);
    loop {
        let mut key = rs_level_load_PollInputEvents();
        if process_ui {
            key = level_load_w_ui_process(key, 1);
        }
        if key_handler.is_null() {
            return key;
        }
        level_load_w_key_handler(key_handler, key);
        if key == 0 {
            return key;
        }
    }
}

/// 0x4328a0
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_input_flush() {
    count(F_INPUT_FLUSH);
    level_load_w_key_flush();
    level_load_w_mouse_flush();
}

/// One "<label>: %d%%" line of the gr_info statistics.
unsafe fn info_line(y: i32, label: &[u8], time: *const i32) {
    let sb = addr_of_mut!(string_buffer) as *mut u8;
    let p = time.read_volatile().wrapping_mul(100).wrapping_div(addr_of!(gr_info_total_time).read_volatile());
    Out(sb).s(label).s(b": ").d(p, 0).s(b"%").end();
    level_load_w_gr_string(0, y, sb, font_small, gr_string_mode);
}

/// 0x4328b0
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_FrameEnd() {
    count(F_FRAME_END);
    let state = level_load_w_gameseq_get_state();
    let (mut tw, mut th) = (0i32, 0i32);

    if level_load_r_status_showing() != 0 {
        let msg = addr_of!(game_status_message) as cstr;
        if !same_n(msg, b"Screenshot written to\0".as_ptr(), 20) || flags() & GF_SCREENSHOT == 0 {
            level_load_w_gr_get_string_size(&mut tw, &mut th, msg, -1, font_small);
            level_load_w_gr_set_color(0, 0, 0, 192);
            level_load_w_gr_rect(8, 18, tw.wrapping_add(2), th.wrapping_add(2), gr_rect_mode, 1.0);
            level_load_w_gr_set_color(255, 255, 255, 128);
            level_load_w_gr_string(10, 20, msg, font_small, gr_string_mode);
        }
    }
    level_load_w_gr_reset_clip();

    // The frame rate, only on the HUD (no screen open).
    if on(addr_of!(Gamewide_show_framerate)) && level_load_w_interface_get_screen() == 0 {
        let mut buf = [0u8; 64];
        level_load_r_format_fps(buf.as_mut_ptr());
        level_load_w_gr_get_string_size(&mut tw, &mut th, buf.as_ptr(), -1, font_small);
        level_load_w_gr_set_color(0, 0, 0, 192);
        let x = level_load_w_gr_screen_width() - 72;
        let y = level_load_w_gr_screen_height() - 12;
        level_load_w_gr_rect(x, y, tw.wrapping_add(4), th.wrapping_add(4), gr_rect_mode, 1.0);
        level_load_w_gr_set_color(0x60, 0x60, 0x60, 255);
        let x = level_load_w_gr_screen_width() - 70;
        let y = level_load_w_gr_screen_height() - 10;
        level_load_w_gr_string(x, y, buf.as_ptr(), font_small, gr_string_mode);
    }

    // Never shown in the game: nothing adds to gr_info_total_time (D3104).
    if on(addr_of!(Gamewide_show_gr_info)) && addr_of!(gr_info_total_time).read_volatile() != 0 {
        info_line(0, b"PointRotation", addr_of!(gr_info_point_rotation_time));
        let mut y = level_load_w_gr_get_font_height(font_small).wrapping_add(1);
        info_line(y, b"Backface/FrustumCulling", addr_of!(gr_info_backface_time));
        y = y.wrapping_add(level_load_w_gr_get_font_height(font_small).wrapping_add(1));
        info_line(y, b"Z-SortingFaces", addr_of!(gr_info_zsort_time));
        y = y.wrapping_add(level_load_w_gr_get_font_height(font_small).wrapping_add(1));
        info_line(y, b"SmoothVertexLighting", addr_of!(gr_info_smooth_lighting_time));
        y = y.wrapping_add(level_load_w_gr_get_font_height(font_small).wrapping_add(1));
        info_line(y, b"PolygonRendering", addr_of!(gr_info_polygon_time));
        y = y.wrapping_add(level_load_w_gr_get_font_height(font_small).wrapping_add(1));
        info_line(y, b"EverythingElse", addr_of!(gr_info_everything_else_time));
        level_load_w_gr_get_font_height(font_small);
        gr_info_total_time = 0;
        gr_info_everything_else_time = 0;
        gr_info_polygon_time = 0;
        gr_info_smooth_lighting_time = 0;
        gr_info_zsort_time = 0;
        gr_info_backface_time = 0;
        gr_info_point_rotation_time = 0;
    }

    let (mut mx, mut my) = (0i32, 0i32);
    level_load_w_mouse_get_pos(&mut mx, &mut my, addr_of_mut!(game_mouse_z));
    if on(addr_of!(cursor_visible)) {
        rs_level_load_cursor_draw(mx, my);
    }
    if flags() & GF_MULTIPLAYER != 0 && on(addr_of!(frame_debug_flag_5fc01e)) {
        level_load_w_debug_noop_frame_end(0, 10, 10);
    }
    if state == STATE_GAME && on(addr_of!(frame_show_loading_icon)) {
        rs_level_load_draw_loading_icon();
    }
    frame_last_mouse_x = mx;
    frame_last_mouse_y = my;
    if flags() & GF_SCREENSHOT != 0 {
        rs_level_load_screenshot_save();
        game_flags = flags() & !GF_SCREENSHOT;
    }
    if flags() & GF_NO_FLIP == 0 {
        level_load_w_gr_flip();
    }
    game_flags = flags() & !GF_NO_FLIP;
    level_load_w_snd_do_frame();
}

/// 0x432d60
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_draw_loading_icon() {
    count(F_LOADING_ICON);
    level_load_w_gr_bitmap(hud_loading_bm, 291, 108, gr_mode_ui_bitmap);
}
/// 0x432d80
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_game_pause_count_dec() {
    count(F_PAUSE_DEC);
    level_load_w_DecrementPauseCounter();
    game_pause_count = addr_of!(game_pause_count).read_volatile().wrapping_sub(1);
}
/// 0x432d90
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_game_pause_count_inc() {
    count(F_PAUSE_INC);
    level_load_w_IncrementPauseCounter();
    game_pause_count = addr_of!(game_pause_count).read_volatile().wrapping_add(1);
}
/// 0x432da0
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_game_is_paused() -> bool {
    count(F_IS_PAUSED);
    flags() & GF_PAUSED != 0
}

/// 0x432db0
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_gameplay_load_cursors() {
    count(F_LOAD_CURSORS);
    cursor_walk_bm = level_load_w_bm_load(b"cursor-walk.vbm\0".as_ptr(), -1, -1);
    cursor_target_bm = level_load_w_bm_load(b"cursor-target.vbm\0".as_ptr(), -1, -1);
    cursor_spot_walkto_bm = level_load_w_bm_load(b"cursorspot-walkto.vbm\0".as_ptr(), -1, -1);
    cursor_spot_target_bm = level_load_w_bm_load(b"cursorspot-target.vbm\0".as_ptr(), -1, -1);
    cursor_spot_invalid_bm = level_load_w_bm_load(b"cursorspot-invalid.vbm\0".as_ptr(), -1, -1);
    hud_loading_bm = level_load_w_bm_load(b"hud-loading.tga\0".as_ptr(), -1, -1);
    cursor_url_bm = level_load_w_bm_load(b"cursor-url.vbm\0".as_ptr(), -1, -1);
    cursor_hover_bm = level_load_w_bm_load(b"cursor-hover.vbm\0".as_ptr(), -1, -1);
}
/// 0x432e50
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_cursor_set_type(bm: i32) {
    count(F_CURSOR_TYPE);
    cursor_type = bm;
}
/// 0x432e60
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_cursor_draw(x: i32, y: i32) {
    count(F_CURSOR_DRAW);
    let (mut x, mut y) = (x, y);
    level_load_w_gr_set_color(255, 255, 255, 255);
    let scale = match addr_of!(resolution_index).read_volatile() {
        2 => w(1.6f32),
        1 => w(1.25f32),
        _ => 1.0,
    };
    let (mut bw, mut bh) = (0i32, 0i32);
    level_load_w_bm_get_dimensions(addr_of!(cursor_type).read_volatile(), &mut bw, &mut bh);
    let bm = addr_of!(cursor_type).read_volatile();
    if bm == cursor_target_bm {
        x = x.wrapping_add(cvtt(bw as f64 * scale * -0.5));
        y = y.wrapping_add(cvtt(bh as f64 * scale * -0.5));
    }
    level_load_w_gr_bitmap_stretched(bm, x, y, cvtt(bw as f64 * scale), cvtt(bh as f64 * scale), 0, 0, bw, bh, gr_bitmap_wrap_mode);
}
/// 0x432f50
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_script_disable_player_input() {
    count(F_INPUT_OFF);
    (addr_of_mut!(player_input) as *mut u32).write(0);
    game_flags |= GF_NO_INPUT;
}
/// 0x432f70
#[no_mangle]
pub unsafe extern "C" fn rs_level_load_script_enable_player_input() {
    count(F_INPUT_ON);
    game_flags &= !GF_NO_INPUT;
}
