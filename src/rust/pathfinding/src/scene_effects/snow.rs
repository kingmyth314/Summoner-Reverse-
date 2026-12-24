//! scene_effects: game/unnamed_lamp_glow_0x4c0a40.cpp (the halo sprites on lamps) and game/unnamed_snow_0x4946a0.cpp
//! (the falling snow: a 15 x 15 grid of 5 m cells around the camera, 32 flakes each from a pool of 100 blocks).

use super::layout::*;
use super::*;
use crate::glue::{cvtt, sqrt_f64};
use core::mem::size_of;
use core::ptr::{addr_of, addr_of_mut, null_mut};

// ---- unnamed_lamp_glow_0x4c0a40.cpp -----------------------------------------------------------------------------------------------

#[inline(always)]
unsafe fn glow_at(i: i32) -> *mut LampGlow {
    (addr_of_mut!(lamp_glows) as *mut LampGlow).offset(i as isize)
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_lamp_glow_load() {
    called(F_GLOW_LOAD);
    lamp_glow_bitmap = scene_effects_cb_bm_load(cs!("WolongLampGlow01.tga"));
    lamp_glow_count = 0;
}

/// No bound check, as the original: a 301st glow lands behind the array.
#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_lamp_glow_add(pos: *const V3, radius: f32) -> i32 {
    called(F_GLOW_ADD);
    let index = lamp_glow_count;
    *glow_at(index) = LampGlow { pos: *pos, size: radius * 5.0, alpha: 0.0, _unk14: 0 };
    lamp_glow_count = index + 1;
    index
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_lamp_glow_forget() {
    called(F_GLOW_FORGET);
    lamp_glow_count = 0;
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_lamp_glow_set(index: i32, pos: *const V3, radius: f32) {
    called(F_GLOW_SET);
    let g = glow_at(index);
    (*g).pos = *pos;
    (*g).size = radius * 5.0;
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_lamp_glow_draw(index: i32) {
    called(F_GLOW_DRAW);
    let g = glow_at(index);
    if (*g).alpha != 0.0 {
        scene_effects_cb_set_texture(lamp_glow_bitmap, -1);
        scene_effects_cb_bitmap_3d(addr_of_mut!((*g).pos), 0.0, (*g).size * (*g).alpha, gr_mode_lamp_glow);
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_lamp_glow_fade_out(index: i32, frametime: f32) {
    called(F_GLOW_FADE_OUT);
    let g = glow_at(index);
    if (*g).alpha > 0.0 {
        let a = (w((*g).alpha) - w(frametime) * 3.0) as f32;
        (*g).alpha = if a <= 0.0 { 0.0 } else { a };
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_lamp_glow_fade_in(index: i32, frametime: f32) {
    called(F_GLOW_FADE_IN);
    let g = glow_at(index);
    if (*g).alpha < 1.0 {
        let a = (w((*g).alpha) + w(frametime) * 6.0) as f32;
        (*g).alpha = if a >= 1.0 { 1.0 } else { a };
    }
}

// ---- unnamed_snow_0x4946a0.cpp ------------------------------------------------------------------------------------------------------

const CELL_SIZE: f32 = 5.0;
const FALL_RATE: f32 = 2.6666667; // flakes respawned per cell and second
const G: i32 = GRID as i32;

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_snow_cell_alloc() -> *mut Flake {
    called(F_SNOW_ALLOC);
    for idx in 0..POOL_BLOCKS {
        let byte = (addr_of_mut!(snow_cell_used) as *mut u8).add(idx >> 3);
        let mask = 1u8 << (idx & 7);
        if *byte & mask == 0 {
            *byte |= mask;
            return (addr_of_mut!(snow_cell_pool) as *mut Flake).add(idx * FLAKES);
        }
    }
    null_mut()
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_snow_cell_free(block: *mut Flake) {
    called(F_SNOW_FREE);
    if block.is_null() {
        return;
    }
    let flake = (block as isize - addr_of!(snow_cell_pool) as isize) / size_of::<Flake>() as isize;
    let idx = (flake / FLAKES as isize) as i32;
    let byte = (addr_of_mut!(snow_cell_used) as *mut u8).offset((idx >> 3) as isize);
    *byte &= !(1u8 << (idx & 7));
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_snow_cell_reset(c: *mut SnowCell) {
    called(F_SNOW_RESET);
    (*c).flakes = null_mut();
}

#[inline(always)]
unsafe fn offset_of_dir(dir: u8) -> V3 {
    *(addr_of!(snow_offsets) as *const V3).add(dir as usize)
}
#[inline(always)]
unsafe fn cell_top(c: *const SnowCell) -> V3 {
    v3((*c).x as f32 * CELL_SIZE, snow_base_y, (*c).z as f32 * CELL_SIZE)
}
/// Flake i from the scroll row, t seconds of fall below the cell's top: three random draws (direction, x and z
/// jitter).
#[inline(always)]
unsafe fn new_flake(c: *const SnowCell, i: i32, top: V3, t: f32) {
    let k = snow_scroll_row.wrapping_add(i).wrapping_rem(FLAKES as i32);
    let f = (*c).flakes.offset(k as isize);
    let dir = cvtt(w(scene_effects_cb_frand()) * 32.0) as u8;
    (*f).dir = dir;
    let mut p = add(scale(offset_of_dir(dir), t), top);
    p.x += scene_effects_cb_frand_range(-5.0, 5.0);
    p.z += scene_effects_cb_frand_range(-5.0, 5.0);
    (*f).pos = p;
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_snow_cell_fill(c: *mut SnowCell) {
    called(F_SNOW_FILL);
    if (*c).flakes.is_null() {
        return;
    }
    let top = cell_top(c);
    let mut t = 12.0f32;
    for i in 0..FLAKES as i32 {
        new_flake(c, i, top, t);
        t -= 0.375;
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_snow_cell_fill_count(c: *mut SnowCell, n: i32) {
    called(F_SNOW_FILL_COUNT);
    if (*c).flakes.is_null() {
        return;
    }
    let top = cell_top(c);
    let mut t = (n as f64 / w(FALL_RATE)) as f32;
    let step = (w(t) / n as f64) as f32;
    for i in 0..n {
        new_flake(c, i, top, t);
        t -= step;
    }
}

/// True when the cell has no block afterwards: out of view (its block given back) or the pool is used up.
#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_snow_cell_update(c: *mut SnowCell) -> bool {
    called(F_SNOW_CELL_UPDATE);
    let edge = |v: i32, half: f64| ((w(v as f32) + half) * 5.0) as f32;
    let mut mins = v3(edge((*c).x, -0.5), snow_camera_y, edge((*c).z, -0.5));
    let mut maxs = v3(edge((*c).x, 0.5), snow_base_y, edge((*c).z, 0.5));
    if scene_effects_cb_cull_box(&mut mins, &mut maxs) {
        if !(*c).flakes.is_null() {
            rs_scene_effects_snow_cell_free((*c).flakes);
            (*c).flakes = null_mut();
        }
        return true;
    }
    if (*c).flakes.is_null() {
        (*c).flakes = rs_scene_effects_snow_cell_alloc();
    }
    (*c).flakes.is_null()
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_snow_start() {
    called(F_SNOW_START);
    snow_flake_bm = scene_effects_cb_bm_load(cs!("SnowFlake.tga"));
    let records = addr_of_mut!(snow_cell_records) as *mut SnowCell;
    for k in 0..GRID * GRID {
        *slot(0, 0).add(k) = records.add(k);
        rs_scene_effects_snow_cell_reset(records.add(k));
    }
    snow_cell_used = [0; 13];
    for i in 0..FLAKES {
        let v = (addr_of_mut!(snow_offsets) as *mut V3).add(i);
        scene_effects_cb_random_unit_vector(v);
        *v = scale(*v, 0.5);
        (*v).y -= 1.5;
    }
    snow_scroll_row = 0;
    snow_scroll_accum = 0.0;
    snow_active = true;
    snow_reset_cells = true;
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_snow_stop() {
    called(F_SNOW_STOP);
    snow_active = false;
}

#[inline(always)]
unsafe fn slot(i: usize, j: usize) -> *mut *mut SnowCell {
    (addr_of_mut!(snow_cells) as *mut *mut SnowCell).add(i * GRID + j)
}
#[inline(always)]
unsafe fn refill(c: *mut SnowCell) {
    if !rs_scene_effects_snow_cell_update(c) {
        rs_scene_effects_snow_cell_fill(c);
    }
}

/// The visible height range: the view's vertical fov around its pitch, out to the fog distance.
#[inline(always)]
unsafe fn height_range(eye: V3, fvec: V3) {
    let fog_far = scene_effects_cb_fog_far();
    let horiz = sqrt_f64(w(fvec.x) * w(fvec.x) + w(fvec.z) * w(fvec.z)) as f32;
    if horiz == 0.0 {
        if fvec.y >= 0.0 {
            snow_base_y = eye.y + fog_far;
            snow_camera_y = eye.y;
        } else {
            snow_base_y = eye.y;
            snow_camera_y = eye.y - fog_far;
        }
        return;
    }
    let pitch = atanf(fvec.y / horiz);
    let (mut h_fov, mut v_fov) = (0.0f32, 0.0f32);
    scene_effects_cb_view_fov(&mut h_fov, &mut v_fov);
    let half = v_fov * 0.017453292 * 0.5;
    let reach = |angle: f64| (w(sin(angle) as f32) * w(fog_far) + w(eye.y)) as f32;
    let top = reach(w(half) + w(pitch));
    snow_base_y = if top > eye.y { top } else { eye.y };
    let bottom = reach(w(pitch) - w(half));
    snow_camera_y = if bottom < eye.y { bottom } else { eye.y };
}

/// The camera moved one cell along x or z (or not at all): the row or column left behind goes to the other side.
#[inline(always)]
unsafe fn scroll_grid() {
    let centre = || *slot(7, 7);
    if snow_grid_x > (*centre()).x {
        for j in 0..GRID {
            let c = *slot(0, j);
            for i in 0..GRID - 1 {
                *slot(i, j) = *slot(i + 1, j);
            }
            (*c).x = (*c).x.wrapping_add(G);
            *slot(GRID - 1, j) = c;
            // The original's slip, kept: towards +x a cell fills when update says it has no block, the other three
            // directions when it has one, so the cells that scroll in here keep their old flakes.
            if rs_scene_effects_snow_cell_update(c) {
                rs_scene_effects_snow_cell_fill(c);
            }
        }
    } else if snow_grid_x < (*centre()).x {
        for j in 0..GRID {
            let c = *slot(GRID - 1, j);
            for i in (1..GRID).rev() {
                *slot(i, j) = *slot(i - 1, j);
            }
            (*c).x = (*c).x.wrapping_sub(G);
            *slot(0, j) = c;
            refill(c);
        }
    }
    if snow_grid_z > (*centre()).z {
        for i in 0..GRID {
            let c = *slot(i, 0);
            for j in 0..GRID - 1 {
                *slot(i, j) = *slot(i, j + 1);
            }
            (*c).z = (*c).z.wrapping_add(G);
            *slot(i, GRID - 1) = c;
            refill(c);
        }
    } else if snow_grid_z < (*centre()).z {
        for i in 0..GRID {
            let c = *slot(i, GRID - 1);
            for j in (1..GRID).rev() {
                *slot(i, j) = *slot(i, j - 1);
            }
            (*c).z = (*c).z.wrapping_sub(G);
            *slot(i, 0) = c;
            refill(c);
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_snow_update(frametime: f32) {
    called(F_SNOW_UPDATE);
    if !snow_active || !Snow_enabled {
        return;
    }
    let mut eye = v3(0.0, 0.0, 0.0);
    let mut fvec = v3(0.0, 0.0, 0.0);
    scene_effects_cb_view(&mut eye, &mut fvec);
    height_range(eye, fvec);

    let cell = |v: f32| {
        let c = cvtt(w(v) * w(0.2) + 0.5);
        if v > -0.5 {
            c
        } else {
            c.wrapping_sub(1)
        }
    };
    snow_grid_x = cell(eye.x);
    snow_grid_z = cell(eye.z);

    let one_step = |d: i32| d.wrapping_add(1) as u32 <= 2; // abs(d) <= 1
    let centre = *slot(7, 7);
    if !snow_reset_cells
        && one_step(snow_grid_x.wrapping_sub((*centre).x))
        && one_step(snow_grid_z.wrapping_sub((*centre).z))
    {
        scroll_grid();
    } else {
        for i in 0..GRID {
            for j in 0..GRID {
                let c = *slot(i, j);
                (*c).x = snow_grid_x.wrapping_add(i as i32 - 7);
                (*c).z = snow_grid_z.wrapping_add(j as i32 - 7);
                refill(c);
            }
        }
        snow_reset_cells = false;
    }

    // the flakes fall; n new ones per cell start at the top
    snow_scroll_accum = (w(snow_scroll_accum) + w(FALL_RATE) * w(frametime)) as f32;
    let n = cvtt(w(snow_scroll_accum));
    for k in 0..GRID * GRID {
        let c = *slot(0, 0).add(k);
        let was_empty = (*c).flakes.is_null();
        if rs_scene_effects_snow_cell_update(c) {
            continue;
        }
        if was_empty {
            rs_scene_effects_snow_cell_fill(c);
            continue;
        }
        for i in 0..FLAKES {
            let f = (*c).flakes.add(i);
            (*f).pos = add((*f).pos, scale(offset_of_dir((*f).dir), frametime));
        }
        if n > 0 {
            rs_scene_effects_snow_cell_fill_count(c, n);
        }
    }
    snow_scroll_accum -= n as f32;
    snow_scroll_row = snow_scroll_row.wrapping_add(n).wrapping_rem(FLAKES as i32);
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_snow_render() {
    called(F_SNOW_RENDER);
    if !snow_active || !Snow_enabled || !Snow_render {
        return;
    }
    scene_effects_cb_set_texture(snow_flake_bm, -1);
    scene_effects_cb_set_color(255, 255, 255, 255);
    for k in 0..GRID * GRID {
        let flakes = (**slot(0, 0).add(k)).flakes;
        if !flakes.is_null() {
            for i in 0..FLAKES {
                scene_effects_cb_bitmap_3d(addr_of_mut!((*flakes.add(i)).pos), 0.0, 0.07, gr_mode_particle_additive);
            }
        }
    }
}

const ARG_NONE: u32 = 0x01;
const ARG_TRUE: u32 = 0x40;
const ARG_FALSE: u32 = 0x80;

/// The console's bool command macro: set, clear or toggle; the help; the status.
#[inline(always)]
unsafe fn bool_command(var: *mut bool, command: *const u8, name: *const u8) {
    if calling_a_command_function != 0 {
        scene_effects_cb_process_command((ARG_TRUE | ARG_FALSE | ARG_NONE) as i32); console_stop!();
        if arg_type & ARG_TRUE != 0 {
            *var = true;
        } else if arg_type & ARG_FALSE != 0 {
            *var = false;
        } else if arg_type & ARG_NONE != 0 {
            *var = !*var;
        }
    }
    if doing_help_for_comand != 0 {
        let usage = cs!("Usage: %s [bool]\nSets %s to true or false. If nothing passed, then toggles it\n");
        scene_effects_cb_printf_ss(usage, command, name);
    }
    if checking_status_for_command != 0 {
        scene_effects_cb_printf_ss(cs!("%s is %s\n"), command, if *var { cs!("TRUE") } else { cs!("FALSE") });
    }
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_cmd_snow() {
    called(F_CMD_SNOW);
    bool_command(addr_of_mut!(Snow_enabled), cs!("snow"), cs!("Snow_enabled"));
}

#[no_mangle]
pub unsafe extern "C" fn rs_scene_effects_cmd_snow_render() {
    called(F_CMD_SNOW_RENDER);
    bool_command(addr_of_mut!(Snow_render), cs!("snow_render"), cs!("Snow_render"));
}
