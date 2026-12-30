//! What drawing the scene changes in the game's data, kept from the mode's start to its end. The lists of the last frame matter most: the next frame's
//! camera and cursor still read them. Found by reading render_scene.rs, scene_effects and gr3d.rs, and checked by comparing
//! the exe's whole data before and after a visit (notes/r22-photo.md); what still differs is worked out anew by every drawing.
use crate::data::gr_auto::vsdk_unnamed_gr_3d_0x50d9b0 as g3;
use crate::data::gr_auto::vsdk_unnamed_lights_0x51e070 as li;
use crate::data::party_auto::game_unnamed_camera_0x4778b0 as cam;
use crate::data::scene_auto::game_levelrender as lr;
use crate::data::scene_auto::game_unnamed_lobj_raycast_0x4ae890 as ray;
use crate::data::scene_auto::game_unnamed_render_scene_0x481680 as rs;
use crate::data::scene_auto::game_unnamed_snow_0x4946a0 as sn;
use crate::data::first_auto::vsdk_gr as gr;
use crate::repro_host::rand::{repro_rand_get, repro_rand_set, RandState};
use crate::scene_effects::layout as fx;
use alloc::vec::Vec;
use core::mem::size_of_val;
use core::ptr::{addr_of, addr_of_mut};

type P = *mut u8;
// render_scene.rs
const O_NEXT: usize = 0x8;
const O_FLAGS: usize = 0x94;
const CH_LIVE_NEXT: usize = 0x330;
const CH_AI_FLAGS: usize = 0x348 + 0x58;
const S3_NUM_LOBJS: usize = 0x38;
const S3_LOBJS: usize = 0x40;
const L_SIZE: usize = 0x90;
const L_FLAGS: usize = 0x10;
const LS_SIZE: usize = 0xc;
const LS_FLAGS: usize = 0x4;
const LRS_FADE: u32 = 0xf;
const LRS_ALPHA: u32 = 0xff0;
const GLOW_SIZE: usize = 4;

extern "C" {
    static mut obj_active_list: u8;
    static mut living_list: u8;
    static mut level_s3d: u8;
    static mut game_flags: i32;
    static mut reported_frametime: f32;
    static mut Players: [u8; 5 * 0x1a0]; // the heroes' places on the screen
    static mut attached_light_slots: [u8; 24 * 0x98];
    static mut fx_rec98_array: [u8; 384 * 0x98];
}

/// Bytes of the game and where they were.
pub struct Kept {
    parts: Vec<(P, usize)>,
    bytes: Vec<u8>,
    rand: RandState,
    shadows: crate::real_shadows::Memory,
}

macro_rules! all {
    ($v:ident, $($m:ident: $($n:ident)*;)*) => {
        $($($v.push((addr_of_mut!($m::$n) as P, size_of_val(&*addr_of!($m::$n))));)*)*
    };
}

unsafe fn list(v: &mut Vec<(P, usize)>, head: P, next: usize, field: usize) {
    let mut o = (head.add(next) as *const P).read_unaligned();
    while o != head && !o.is_null() {
        v.push((o.add(field), 4));
        o = (o.add(next) as *const P).read_unaligned();
    }
}

unsafe fn lobjs() -> (P, usize) {
    let s = addr_of_mut!(level_s3d);
    ((s.add(S3_LOBJS) as *const P).read(), (s.add(S3_NUM_LOBJS) as *const i32).read().max(0) as usize)
}

unsafe fn parts() -> Vec<(P, usize)> {
    let mut v: Vec<(P, usize)> = Vec::new();
    all!(v,
        rs: level_rendered_layer levelrender_fade_alpha levelrender_eye_pos levelrender_eye_orient levelrender_22ea498 hover_tint_obj hover_tint_obj_r
            hover_tint_obj_g hover_tint_obj_b hover_tint_char hover_tint_char_r hover_tint_char_g hover_tint_char_b levelrender_attach_list
            levelrender_sort_list levelrender_opaque_list levelrender_attach_count levelrender_sort_count levelrender_opaque_count
            levelrender_entry_pool levelrender_entry_pool_cursor levelrender_num_float_texts levelrender_float_texts levelrender_hover_target
            levelrender_level_lights levelrender_level_light_handles levelrender_num_level_lights overhead_label_slot_used overhead_label_slot_owner
            overhead_label_positions lamp_glows_pending fog_fade_amount levelrender_flag_22fb6f7 levelrender_22fb6f6 level_vis_cache_key
            level_vis_dirty levelrender_draw_chain_marker levelrender_fx_char levelrender_fx_char_tint_r levelrender_fx_char_tint_g
            levelrender_fx_char_tint_b Cull_ground levelrender_22ec4c4 levelrender_22f8ce4 levelrender_22f8cfc levelrender_22f9554 levelrender_59bd8c;
        g3: Gr_3d_zmult gr_view_zfar gr_view_matrix gr_view_pos gr_light_matrix gr_light_base gr_eye_matrix gr_eye_pos gr_matrix_scale
            gr_instance_stack gr_frustum_planes gr_frustum_fog_plane gr_saved_3d_state gr_view_clip_height gr_view_clip_width gr_num_user_clip_planes
            gr_user_clip_planes gr_projection_xadd gr_projection_yadd gr_projection_xmul gr_projection_xmul_copy gr_projection_ymul
            gr_projection_ymul_neg gr_one_over_matrix_scale_z gr_far_clip_enabled gr_far_clip_dist gr_far_clip_z gr_view_depth_scale
            gr_instance_depth gr_num_frustum_planes;
        gr: gr_fade_level gr_fade_time gr_fade_state;
        sn: snow_grid_x snow_grid_z snow_cell_records snow_offsets snow_camera_y snow_reset_cells snow_cells snow_cell_pool snow_base_y snow_cell_used
            snow_scroll_row snow_scroll_accum snow_active;
        fx: num_blob_shadows blob_shadows decal_nodes decal_records decal_verts decal_free decal_active decal_age decal_vert_ptrs lamp_glows
            lamp_glow_count lobj_face_marks lobj_face_mark_offsets;
        li: lights_selection_counts lights_selection lights light_list_head light_change_count light_count lights_selection_depth lights_shade_calls
            lights_shade_light_total;
        lr: levelrender_lights_dirty;
        ray: lobj_last_hit_face lobj_last_hit_index;
        cam: camera_num_occluders;
    );
    v.push((addr_of_mut!(game_flags) as P, 4));
    v.push((addr_of_mut!(reported_frametime) as P, 4));
    v.push((addr_of_mut!(Players) as P, 5 * 0x1a0));
    v.push((addr_of_mut!(attached_light_slots) as P, 24 * 0x98));
    v.push((addr_of_mut!(fx_rec98_array) as P, 384 * 0x98));
    list(&mut v, addr_of_mut!(obj_active_list), O_NEXT, O_FLAGS);
    list(&mut v, addr_of_mut!(living_list), CH_LIVE_NEXT, CH_AI_FLAGS);
    let (l, n) = lobjs();
    for i in 0..if l.is_null() { 0 } else { n } {
        v.push((l.add(i * L_SIZE + L_FLAGS), 4));
    }
    if !rs::levelrender_lobj_states.is_null() {
        v.push((rs::levelrender_lobj_states as P, n * LS_SIZE));
    }
    if !rs::levelrender_lobj_glow_map.is_null() {
        v.push((rs::levelrender_lobj_glow_map as P, n * GLOW_SIZE));
    }
    v
}

impl Kept {
    pub unsafe fn take() -> Kept {
        let parts = parts();
        let mut bytes = Vec::with_capacity(parts.iter().map(|p| p.1).sum());
        for &(p, n) in &parts {
            bytes.extend_from_slice(core::slice::from_raw_parts(p, n));
        }
        let mut rand = RandState { holdrand: 0, calls: 0, log_n: 0 };
        repro_rand_get(&mut rand);
        Kept { parts, bytes, rand, shadows: crate::real_shadows::memory() }
    }
    pub unsafe fn put_back(&self) {
        let mut at = 0;
        for &(p, n) in &self.parts {
            core::ptr::copy_nonoverlapping(self.bytes.as_ptr().add(at), p, n);
            at += n;
        }
        repro_rand_set(&self.rand);
        crate::real_shadows::remember(&self.shadows);
    }
}

/// Every wall is solid: the ones the game had made see-through stood in its own camera's way, and with the clocks still they would stay half gone.
pub unsafe fn solid_walls() {
    cam::camera_num_occluders = 0;
    let states = rs::levelrender_lobj_states as P;
    if !states.is_null() {
        for i in 0..lobjs().1 {
            let f = states.add(i * LS_SIZE + LS_FLAGS) as *mut u32;
            *f = *f & !LRS_FADE | LRS_ALPHA;
        }
    }
}
