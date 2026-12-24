//! Round 11 of the parallel Rust port (2026-12-19): characters, motion. The movement, ground, head, move and per-frame
//! functions of game/living_entity.cpp (Sum.exe 0x44f020-0x462ebf): being placed and grounded, line of sight, sizes and
//! distances, the locomotion blend, the navigation-mesh clip, the AI step and the corpse's frame, footsteps, playing a
//! move and asking about it, move fades, mounts. 60 functions (src/rust/notes/char_motion.md).
//!
//! Each `rs_char_motion_<name>` behaves as `Character::<name>` of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`), read in the clang assembly of the unit (2026-12-19):
//! - An expression of several operations is evaluated in f64 and rounded at its store, argument or return; a single
//!   `+ - * /` of two floats is the same in f32.
//! - Where clang compares an unrounded sum with an odd double (`len() > 0.1f` against 0.1000000052, `len_sq() < 0.1f`
//!   against 0.0999999978) it has folded the rounding of the returned float into the constant: the Rust rounds to f32
//!   and compares.
//! - A move record travels as an `int` (D303): the Rust sign-extends it back to a pointer, as clang does.
//! - Array indexes are not checked, as in the C++ (wrapping pointer arithmetic), so nothing stops here where the C++
//!   would read on.
//!
//! The data stays C++'s; `layout.rs` mirrors the records (shared with char_records and char_harm). Every call out goes
//! through an `extern "C"` shim `char_motion_cb_*` (src/decomp/modern/rust_char_motion.cpp) to the public C++ name. Calls
//! between this module's own functions are Rust calls. The unit's `profile_label` locals are empty inlines in this build
//! (vsdk/os/profile.h): no function here has a destructor to run.
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::missing_safety_doc)]
#![allow(unexpected_cfgs)]

#[allow(dead_code)]
#[path = "char_motion/layout.rs"] // spelled out: the difftest includes this file by path
pub mod layout;

/// The arithmetic worth a host test.
pub mod maths {
    use super::layout::vector3;
    use crate::glue::sqrt_f64;

    /// The evaluation type of the 64-bit build. `--cfg cm_naive` (the difftest's negative control) makes it f32.
    #[cfg(not(cm_naive))]
    pub type Wide = f64;
    #[cfg(cm_naive)]
    pub type Wide = f32;
    #[inline(always)]
    pub fn w(x: f32) -> Wide {
        x as Wide
    }
    #[inline(always)]
    pub fn add(a: vector3, b: vector3) -> vector3 {
        vector3 { x: a.x + b.x, y: a.y + b.y, z: a.z + b.z }
    }
    #[inline(always)]
    pub fn sub(a: vector3, b: vector3) -> vector3 {
        vector3 { x: a.x - b.x, y: a.y - b.y, z: a.z - b.z }
    }
    #[inline(always)]
    pub fn scale(a: vector3, s: f32) -> vector3 {
        vector3 { x: a.x * s, y: a.y * s, z: a.z * s }
    }
    #[inline(always)]
    pub fn div(a: vector3, s: f32) -> vector3 {
        vector3 { x: a.x / s, y: a.y / s, z: a.z / s }
    }
    #[inline(always)]
    pub fn dot(a: vector3, b: vector3) -> f32 {
        (w(a.x) * w(b.x) + w(a.y) * w(b.y) + w(a.z) * w(b.z)) as f32
    }
    #[inline(always)]
    pub fn len_sq(a: vector3) -> f32 {
        dot(a, a)
    }
    #[inline(always)]
    pub fn len(a: vector3) -> f32 {
        sqrt_f64((w(a.x) * w(a.x) + w(a.y) * w(a.y) + w(a.z) * w(a.z)) as f64) as f32
    }
    /// set_locomotion_speed: the new loco_blend for a speed.
    pub fn blend_of_speed(mut speed: f32, walk: f32, run: f32) -> f32 {
        if w(run) - w(0.01) <= w(speed) {
            speed = run;
        }
        if speed <= walk {
            let diff = walk - run;
            if diff < 0.01 && diff > -0.01 {
                return if walk <= 0.0 { 0.0 } else { speed / walk };
            }
            if walk <= 0.0 {
                0.0
            } else {
                (w(speed) / w(walk) / 2.0) as f32
            }
        } else {
            speed -= walk;
            let d = run - walk;
            if d <= 0.0 {
                0.0
            } else {
                (w(speed) / w(d) / 2.0 + 0.5) as f32
            }
        }
    }
    /// The distance covered while the speed goes from `v` to `want` at the acceleration `a`.
    pub fn distance_to_speed(v: f32, want: f32, a: f32) -> f32 {
        let t = ((w(want) - w(v)) / w(a)) as f32;
        (w(v) * w(t) + w(a) * w(t) * w(t) / 2.0) as f32
    }
    /// ai_move_frame: the root speed eased towards the target.
    pub fn ease_speed(mut speed: f32, target: f32, up: f32, down: f32, scale: f32, dt: f32) -> f32 {
        if speed < target {
            speed = (w(speed) + w(up) * w(scale) * w(dt)) as f32;
            if speed > target {
                speed = target;
            }
        }
        if speed > target {
            speed = (w(speed) - w(down) * w(scale) * w(dt)) as f32;
            if speed < target {
                speed = target;
            }
        }
        speed
    }
    /// character_probe_lobj_ground's face index: `face_ptr - faces` of two 32-bit pointers to 20-byte records.
    #[inline(always)]
    pub fn face_index(face_ptr: u32, faces: u32) -> i16 {
        ((face_ptr.wrapping_sub(faces) as i32) >> 2).wrapping_mul(0xCCCC_CCCDu32 as i32) as i16
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn blend() {
            assert_eq!(blend_of_speed(0.0, 2.0, 6.0), 0.0);
            assert_eq!(blend_of_speed(1.0, 2.0, 6.0), 0.25);
            assert_eq!(blend_of_speed(4.0, 2.0, 6.0), 0.75);
            assert_eq!(blend_of_speed(5.995, 2.0, 6.0), 1.0);
            assert_eq!(blend_of_speed(9.0, 2.0, 6.0), 1.0);
            assert_eq!(blend_of_speed(1.0, 2.0, 2.0), 0.5); // no run animation: 0..1 over the walk
            assert_eq!(blend_of_speed(1.0, 0.0, 0.0), 0.0);
        }
        #[test]
        fn easing_stops_at_the_target() {
            assert_eq!(ease_speed(1.0, 2.0, 10.0, 10.0, 1.0, 0.05), 1.5);
            assert_eq!(ease_speed(1.0, 2.0, 100.0, 10.0, 1.0, 0.05), 2.0);
            assert_eq!(ease_speed(3.0, 2.0, 10.0, 10.0, 1.0, 0.05), 2.5);
            assert_eq!(ease_speed(3.0, 2.0, 10.0, 100.0, 1.0, 0.05), 2.0);
        }
        #[test]
        fn faces() {
            assert_eq!(face_index(0x1000 + 20 * 77, 0x1000), 77);
            assert_eq!(face_index(0x8000_0000, 0x8000_0000 - 20 * 3), 3);
        }
        #[test]
        fn stopping() {
            assert_eq!(distance_to_speed(4.0, 0.0, -2.0), 4.0); // v^2 / 2a
        }
    }
}

#[cfg(not(test))]
pub use game::*;

#[cfg(not(test))]
mod game {
    use super::layout::*;
    use super::maths::*;
    use crate::glue::cvtt;
    use core::ffi::c_char;
    use core::ptr::{addr_of, addr_of_mut, null_mut};

    // ---- The counters (the order of the unit; the glue's fn_names follow it) ----
    macro_rules! counters {
        ($($n:ident)*) => { counters!(@ 0usize; $($n)*); };
        (@ $i:expr; $n:ident $($r:ident)*) => { pub const $n: usize = $i; counters!(@ $i + 1; $($r)*); };
        (@ $i:expr;) => { pub const C_FUNCTIONS: usize = $i; };
    }
    counters! {
        C_IS_IN_VIEW C_PLACE_AT_PARTY_START C_PLACE_AT_MARKER C_LOS_TO_POINT C_LOS_TO C_UPDATE_HEAD_LOOK C_SIZE_RADIUS
        C_SIZE_HEIGHT C_SHOWN_HEIGHT C_DISTANCE_BETWEEN_EDGES C_AI_TRAVEL_OFFSET C_WALK_TO_POINT C_AI_ADD_GOAL9 C_FIND_GROUND
        C_PROBE_LOBJ_GROUND C_UPDATE_LAYER C_FIND_OVERLAP C_ANIM_SPEED_AT_BLEND C_GET_698 C_GET_FORWARD_VELOCITY C_GET_SPEED
        C_SET_6AC C_REMAP_IN C_REMAP_OUT C_UPDATE_LOCOMOTION_ANIM C_SET_LOCOMOTION_SPEED C_STOPPING_DISTANCE
        C_DISTANCE_TO_REACH_BLEND C_DISTANCE_TO_REACH_SPEED C_CLIP_MOVE C_AI_MOVE_FRAME C_UPDATE_RENDER_FLAG C_MOVE_FRAME
        C_FIND_FOOT_BONES C_PLAY_FOOTSTEP C_UPDATE_FOOTSTEPS C_GET_ATTACK_RANGE C_START_MOVE_FADE C_PLAY_MOVE C_FIND_MOVE
        C_FIND_MOVE_ALT C_MOVE_PROGRESS C_MOVE_PLAYING C_MOVE_FINISHED C_GET_CURRENT_MOVE C_PICK_TALK_MOVE C_MOVE_HAS_TRIGGER
        C_MOVE_TRIGGER_TIME_LEFT C_MOVE_TRIGGER_MARK C_MOVE_TRIGGER_FIRED C_GET_MOVE_EFFECT C_SET_AI_ACTIVE C_SET_SPEED_SCALE
        C_GET_MOVE_FADE_ALPHA C_GET_MOUNT C_GET_RIDER C_IS_MOUNT C_IS_RIDER C_AI_SUSPENDED C_IS_MOVING
    }
    const _: () = assert!(C_FUNCTIONS == 60);
    pub const C_COUNT: usize = 64;
    rs_counters!(rs_char_motion_counters, CharMotionCounters, C_COUNT);

    /// The planted faults of the acceptance runs (the glue sets it from [Debug] RustCharMotionFault at the first frame; 0
    /// in a game): 1 the locomotion blend 2% low, 2 a corpse leans the other way, 3 the footsteps' lowest pitch 0.8.
    #[no_mangle]
    pub static mut rs_char_motion_fault: i32 = 0;

    type Ch = *mut Character;
    type Ci = *mut u8; // character_instance

    // ---- Constants of the headers (names as there) ----
    const CF_COMBAT_READY: u32 = 0x1;
    const CF_SUMMONLIKE: u32 = 0x2;
    const CF_HIDDEN: u32 = 0x8;
    const CF_DEAD: u32 = 0x80;
    const CF_ON_GROUND: u32 = 0x100000;
    const CF_HEAD_LOOK_DONE: u32 = 0x4000000;
    const CF_NO_GROUND: u32 = 0x80000000;
    const GF_CUTSCENE: i32 = 0x20;
    const AI_FLAG_PLAYER_CONTROL: u32 = 0x1;
    const AI_STATE_COMBAT: i32 = 3;
    const AI_STATE_DISABLED: i32 = 8;
    const AI_STATE_HIDING: i32 = 9;
    const STATUS_SILENCE: i32 = 1;
    const MAX_MOVE_FADES: usize = 5;

    // ---- Records outside layout.rs, by offset (asserted in the glue) ----
    pub const LEVEL_SESSION_TIME: usize = 96;
    pub const LEVEL_PLAYER_STARTS: usize = 104;
    pub const CAMERA_VIEW_POS: usize = 648;
    pub const S3D_NUM_MESHES: usize = 56;
    pub const S3D_MESHES: usize = 64;
    pub const LOBJ_SIZE: usize = 144;
    pub const LOBJ_MESH: usize = 8;
    pub const LOBJ_FLAGS: usize = 16;
    pub const LOBJ_LAYERS: usize = 136;
    pub const GEOMETRY_FACES: usize = 56;
    pub const INSTANCE_CHARACTER: usize = 64;
    pub const INSTANCE_UNKB4: usize = 204;

    #[repr(C)]
    struct navpoint {
        name: [u8; 16],
        heading: f32,
        pos: vector3,
        layer: i32,
        ground_height: f32,
        type_: i32,
        level_item: i32,
    }
    const _: () = assert!(core::mem::size_of::<navpoint>() == 48);
    #[repr(C)]
    pub struct lobj_ray {
        start: vector3,
        dir: vector3,
        radius: f32,
        flags: i32,
        require_flags: u32,
        exclude_flags: u32,
        stop_t: f32,
        face: u32,
        min_radius: f32,
        local_start: vector3,
        local_dir: vector3,
    }
    const _: () = assert!(core::mem::size_of::<lobj_ray>() == 76);
    #[repr(C)]
    pub struct lobj_hit {
        num_hits: i32,
        t: f32,
        pos: vector3,
        normal: vector3,
        _unk20: i32,
        face: i32,
        face_ptr: u32,
    }
    const _: () = assert!(core::mem::size_of::<lobj_hit>() == 44);
    #[repr(C)]
    pub struct s3d_vis_set {
        name: *mut u8,
        count: u16,
        indices: *mut i32,
    }
    #[repr(C)]
    struct loco_blend_set {
        count: i32,
        anim: [i32; 2],
        weight: [f32; 2],
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct trigger {
        id: i32,
        time: f32,
    }
    #[repr(C)]
    pub struct quaternion {
        x: f32,
        y: f32,
        z: f32,
        w: f32,
    }
    const V0: vector3 = vector3 { x: 0.0, y: 0.0, z: 0.0 };
    const M0: matrix = matrix { rvec: V0, uvec: V0, fvec: V0 };
    // min_radius 0 is the C++ constructor's; stop_t and face are never written by the C++ and not read without their flags.
    const fn ray0(start: vector3, dir: vector3) -> lobj_ray {
        lobj_ray {
            start,
            dir,
            radius: 0.0,
            flags: 0,
            require_flags: 0,
            exclude_flags: 0,
            stop_t: 0.0,
            face: 0,
            min_radius: 0.0,
            local_start: V0,
            local_dir: V0,
        }
    }
    const HIT0: lobj_hit = lobj_hit { num_hits: 0, t: 0.0, pos: V0, normal: V0, _unk20: 0, face: 0, face_ptr: 0 };

    extern "C" {
        // The game's data, by its C++ names.
        static mut game_flags: i32;
        static mut game_camera: u8;
        static mut level_info: u8;
        static mut level_s3d: u8;
        static mut level_layer_ground: [*mut s3d_vis_set; 20];
        static mut cur_character: Ch;
        static mut living_list: Character;
        static mut Character_los_enabled: i32;
        static mut reported_frametime: f32;
        static mut move_play_serial: i32;
        static mut move_fades: [move_fade; MAX_MOVE_FADES];
        static mut Ai_paused: u8;
        static mut exp_repro_virtual: i32;
        static character_size_heights: [f32; 4];
        static mut character_size_radii: [f32; 4];

        fn _strnicmp(a: *const c_char, b: *const c_char, n: usize) -> i32;

        // The animation instance.
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_ci_get_bounding_sphere")] fn char_motion_cb_bounding_sphere(i: Ci, centre: *mut vector3, r: *mut f32);
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_ci_start_anim")] fn char_motion_cb_start_anim(i: Ci, anim: i32, weight: f32, held: bool, speed: f32);
        fn char_motion_cb_process(i: Ci, dt: f32);
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_ci_get_anim_time_left")] fn char_motion_cb_anim_time_left(i: Ci, anim: i32) -> f32;
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_ci_get_anim_length")] fn char_motion_cb_anim_length(i: Ci, anim: i32) -> f32;
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_ci_get_bone_world_transform")] fn char_motion_cb_bone_world(i: Ci, bone: i32, orient: *mut matrix, pos: *mut vector3, out_m: *mut matrix, out: *mut vector3);
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_ci_clear_state_anims")] fn char_motion_cb_clear_state_anims(i: Ci);
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_ci_clear_action_anims")] fn char_motion_cb_clear_action_anims(i: Ci);
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_ci_set_state_weight")] fn char_motion_cb_set_state_weight(i: Ci, anim: i32, weight: f32);
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_ci_get_anim_root_speed")] fn char_motion_cb_anim_root_speed(i: Ci, anim: i32) -> f32;
        fn char_motion_cb_root_velocity(i: Ci, out: *mut vector3);
        fn char_motion_cb_sum_root_velocity(i: Ci, out: *mut vector3);
        fn char_motion_cb_motion_delta(i: Ci, dt: f32, out: *mut vector3);
        fn char_motion_cb_turn_delta(i: Ci, dt: f32, out: *mut quaternion);
        fn char_motion_cb_root_offset(i: Ci, dt: f32, out: *mut vector3);
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_ci_get_tag_pos")] fn char_motion_cb_tag_pos(i: Ci, out: *mut vector3, value: *mut i32, tag: i32);
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_ci_anim_trigger_hit")] fn char_motion_cb_trigger_hit(i: Ci, name: *const c_char) -> bool;
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_skeleton_find_mesh_tag")] fn char_motion_cb_find_mesh_tag(ch: *mut u8, name: *const c_char) -> i32;
        // Vectors and matrices (the out-of-line ones).
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_vq_v3_unrotate")] fn char_motion_cb_unrotate(v: *mut vector3, m: *const matrix);
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_vq_v3_is_zero")] fn char_motion_cb_is_zero(v: *const vector3) -> i32;
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_vq_v3_normalize")] fn char_motion_cb_normalize(v: *mut vector3);
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_vq_v3_normalize_safe")] fn char_motion_cb_normalize_safe(v: *mut vector3);
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_vq_distance")] fn char_motion_cb_distance(a: *const vector3, b: *const vector3) -> f32;
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_engine_misc_atan2_fast")] fn char_motion_cb_atan2(y: f32, x: f32) -> f32;
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_matrix_set_from_angles")] fn char_motion_cb_set_from_angles(m: *mut matrix, p: f32, b: f32, h: f32);
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_matrix_extract_angles")] fn char_motion_cb_extract_angles(m: *const matrix, p: *mut f32, b: *mut f32, h: *mut f32);
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_matrix_set_from_axis_angle")] fn char_motion_cb_set_from_axis_angle(m: *mut matrix, axis: *const vector3, angle: f32);
        fn char_motion_cb_mul(out: *mut matrix, a: *const matrix, b: *const matrix);
        // The AI.
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_formation_slot_position")] fn char_motion_cb_formation_slot_position(
            ai: *mut ai_state,
            out: *mut vector3,
            base: *const vector3,
            dir: *const vector3,
            slot: i32,
        );
        fn char_motion_cb_travel_to_xyz(ai: *mut ai_state, p: *const vector3);
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_ai_travel_to_point")] fn char_motion_cb_travel_to_point(ai: *mut ai_state, p: *mut vector3, priority: i32);
        fn char_motion_cb_add_travel(ai: *mut ai_state, p: *mut vector3, layer: i32, priority: i32, walk: bool);
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_ai_is_traveling_sub0")] fn char_motion_cb_is_traveling_sub0(ai: *mut ai_state) -> bool;
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_ai_is_traveling_sub1")] fn char_motion_cb_is_traveling_sub1(ai: *mut ai_state) -> bool;
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_ai_go_idle")] fn char_motion_cb_go_idle(ai: *mut ai_state);
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_ai_go_inactive")] fn char_motion_cb_go_inactive(ai: *mut ai_state);
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_ai_is_mode")] fn char_motion_cb_is_mode(ai: *mut ai_state, mode: i32, sub: i32) -> bool;
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_ai_is_combat_e_or_sneak_attack")] fn char_motion_cb_is_combat_e_or_sneak_attack(ai: *mut ai_state) -> bool;
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_ai_get_combat_style")] fn char_motion_cb_get_combat_style(ai: *mut ai_state) -> i32;
        fn char_motion_cb_goal_find(ai: *mut ai_state, mask: i32, type_: i32, f: i32) -> i32;
        fn char_motion_cb_conversation_is_idle() -> bool;
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_goals_doors_character_is_locally_controlled")] fn char_motion_cb_locally_controlled(c: Ch) -> bool;
        // Bosses.
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_charinfo_boss_radius")] fn char_motion_cb_boss_radius(info: *mut char_info) -> f32;
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_charinfo_boss_height")] fn char_motion_cb_boss_height(info: *mut char_info) -> f32;
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_boss_anim_remap_in")] fn char_motion_cb_boss_remap_in(c: Ch, anims: *mut i32);
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_boss_anim_remap_out")] fn char_motion_cb_boss_remap_out(c: Ch, anims: *mut i32);
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_boss_get_attack_range")] fn char_motion_cb_boss_attack_range(c: Ch, out: *mut f32) -> bool;
        // The level and the navigation mesh.
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_render_scene_char_fog_get_far")] fn char_motion_cb_fog_far() -> f32;
        fn char_motion_cb_cull_sphere(pos: *const vector3, radius: f32) -> bool;
        fn char_motion_cb_raycast_draw_lists(ray: *mut lobj_ray, hit: *mut lobj_hit, index: *mut i32, blocked: *mut bool);
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_game_misc_lobj_raycast_all")] fn char_motion_cb_raycast_all(ray: *mut lobj_ray, hit: *mut lobj_hit);
        fn char_motion_cb_raycast(index: i32, ray: *mut lobj_ray, hit: *mut lobj_hit);
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_goals_doors_lobj_get_layer")] fn char_motion_cb_lobj_get_layer(index: i32) -> i32;
        fn char_motion_cb_layer_error(lobj_index: i32);
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_game_sound_lobj_face_get_surface")] fn char_motion_cb_face_surface(index: i32, face: i32) -> i32;
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_pf_point_is_navigable")] fn char_motion_cb_pf_navigable(p: *const vector3, size: i32, layer: i32) -> bool;
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_pf_slide_move")] fn char_motion_cb_pf_slide(from: *const vector3, to: *const vector3, out: *mut vector3, size: i32, layer: i32) -> bool;
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_pf_find_nearest_navigable_point")] fn char_motion_cb_pf_nearest(p: *mut vector3, size: i32, layer: i32) -> bool;
        fn char_motion_cb_pf_trace(p: *const vector3, layer: i32, dest: *const vector3) -> i32;
        // Objects, effects, sounds.
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_living_from_handle")] fn char_motion_cb_living_from_handle(handle: i32) -> Ch;
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_obj_from_handle")] fn char_motion_cb_obj_from_handle(handle: i32) -> *mut u8;
        fn char_motion_cb_effect_time_left(effect_object: *mut u8) -> f32;
        fn char_motion_cb_fx_remove_missiles_from(anim: i32);
        fn char_motion_cb_fx_add(effect: *const i8, pos: *const vector3, orient: *const matrix) -> i32;
        fn char_motion_cb_fx_attach(effect: *const i8, handle: i32) -> i32;
        fn char_motion_cb_fx_is_finished(fx: i32) -> bool;
        #[cfg_attr(feature = "retired_char_motion", link_name = "_Z14snd_is_playingi")] fn char_motion_cb_snd_is_playing(sig: i32) -> bool;
        #[cfg_attr(feature = "retired_char_motion", link_name = "_Z13snd_stop_fadeii")] fn char_motion_cb_snd_stop_fade(sig: i32, ms: i32);
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_game_sound_sound_play_3d_at")] fn char_motion_cb_sound_play_3d_at(sound: i32, pos: *const vector3) -> i32;
        fn char_motion_cb_snd_get_frequency(sig: i32, out: *mut u32);
        #[cfg_attr(feature = "retired_char_motion", link_name = "_Z17snd_set_frequencyii")] fn char_motion_cb_snd_set_frequency(sig: i32, freq: i32);
        #[cfg_attr(feature = "retired_char_motion", link_name = "rand")] fn char_motion_cb_rand() -> i32;
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_engine_misc_frand_range")] fn char_motion_cb_frand_range(lo: f32, hi: f32) -> f32;
        // The character functions of the other lanes, and the rest.
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_char_harm_is_badly_hurt")] fn char_motion_cb_is_badly_hurt(c: Ch) -> bool;
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_char_harm_has_status")] fn char_motion_cb_has_status(c: Ch, status: i32) -> bool;
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_char_harm_get_max_stat")] fn char_motion_cb_get_max_stat(c: Ch, stat: i32) -> i32;
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_char_harm_update_regen_and_status")] fn char_motion_cb_update_regen_and_status(c: Ch);
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_object_life_process_anim")] fn char_motion_cb_process_anim(c: Ch, dt: f32);
        fn char_motion_cb_find_move(info: *mut char_info, category: i32, id: i32) -> *mut move_info;
        fn char_motion_cb_find_move_alt(info: *mut char_info, category: i32, id: i32) -> *mut move_info;
        #[cfg_attr(feature = "retired_char_motion", link_name = "rs_weapon_is_ranged")] fn char_motion_cb_weapon_is_ranged(weapon: *mut weapon_info) -> bool;
        fn char_motion_cb_ini_boss_height() -> i32;
        fn char_motion_cb_print_blend(name: *const i8, blend: f32);
    }

    // ---- Small accessors ----
    #[inline(always)]
    unsafe fn session_time() -> f32 {
        *(addr_of!(level_info).add(LEVEL_SESSION_TIME) as *const f32)
    }
    #[inline(always)]
    unsafe fn num_lobjs() -> i32 {
        *(addr_of!(level_s3d).add(S3D_NUM_MESHES) as *const i32)
    }
    #[inline(always)]
    unsafe fn lobj(i: i32) -> *mut u8 {
        let base = *(addr_of!(level_s3d).add(S3D_MESHES) as *const *mut u8);
        base.wrapping_offset(i as isize * LOBJ_SIZE as isize)
    }
    #[inline(always)]
    unsafe fn lobj_layer(l: *mut u8, n: usize) -> i32 {
        *(l.add(LOBJ_LAYERS + n) as *const i8) as i32
    }
    #[inline(always)]
    unsafe fn lobj_faces(i: i32) -> u32 {
        let mesh = *(lobj(i).add(LOBJ_MESH) as *const *mut u8);
        *(mesh.add(GEOMETRY_FACES) as *const u32)
    }
    #[inline(always)]
    unsafe fn trig(m: *mut move_info, i: usize) -> trigger {
        *(addr_of!((*m).triggers) as *const trigger).add(i)
    }
    #[inline(always)]
    unsafe fn ai(c: Ch) -> *mut ai_state {
        addr_of_mut!((*c).ai)
    }
    #[inline(always)]
    unsafe fn radius_of(size: i32) -> f32 {
        *(addr_of!(character_size_radii) as *const f32).wrapping_offset(size as isize)
    }
    #[inline(always)]
    unsafe fn height_of(size: i32) -> f32 {
        *(addr_of!(character_size_heights) as *const f32).wrapping_offset(size as isize)
    }

    // ---- In view, placing, line of sight -------------------------------------------------------------------------------

    /// 0x44f020
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_is_in_view(c: Ch, radius_scale: f32) -> bool {
        count(C_IS_IN_VIEW);
        let mut centre = V0;
        let mut r = 0.0f32;
        char_motion_cb_bounding_sphere((*c).instance, &mut centre, &mut r);
        char_motion_cb_unrotate(&mut centre, addr_of!((*c).orient));
        centre = add(centre, (*c).pos);
        if game_flags & GF_CUTSCENE != 0 && (*(*c).info).species == 0x79 {
            centre = add(centre, (*c).centre_offset);
        }
        let far_dist = char_motion_cb_fog_far();
        if far_dist > 0.0 {
            let d = sub(*(addr_of!(game_camera).add(CAMERA_VIEW_POS) as *const vector3), centre);
            if w(len_sq(d)) - w(r) * w(r) * w(radius_scale) > w(far_dist) * w(far_dist) {
                return true;
            }
        }
        if !(*c).info.is_null() && (*(*c).info).species == 0x58 {
            return char_motion_cb_cull_sphere(&centre, (1.5 * w(r) * w(radius_scale)) as f32);
        }
        char_motion_cb_cull_sphere(&centre, r * radius_scale)
    }

    unsafe fn settle_placed(c: Ch) {
        (*c).pos.y += 1.0;
        rs_char_motion_find_ground(c);
        (*c).last_pos = (*c).pos;
        (*c).last_orient = (*c).orient;
        if (*c).flags & CF_DEAD != 0 {
            (*c).death_move = rs_char_motion_find_move(c, 6, (*c).death_move_sub);
            char_motion_cb_start_anim((*c).instance, (*(*c).death_move).anim, 1.0, true, 1.0);
            char_motion_cb_process((*c).instance, 0.0);
            let t = char_motion_cb_anim_time_left((*c).instance, (*(*c).death_move).anim);
            char_motion_cb_process((*c).instance, t);
            (*c).hp = 0.0;
        }
    }
    unsafe fn stand_on(c: Ch, n: *mut navpoint) {
        (*c).pos = (*n).pos;
        char_motion_cb_set_from_angles(addr_of_mut!((*c).orient), 0.0, 0.0, (*n).heading);
        (*c).layer = (*n).layer;
    }

    /// 0x44f1a0
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_place_at_party_start(c: Ch, slot: i32) {
        count(C_PLACE_AT_PARTY_START);
        if slot < 4 {
            let starts = addr_of!(level_info).add(LEVEL_PLAYER_STARTS) as *const *mut u8;
            (*c).start_navpoint = *starts.wrapping_offset(slot as isize);
            stand_on(c, (*c).start_navpoint as *mut navpoint);
        } else {
            let lead = cur_character;
            char_motion_cb_formation_slot_position(
                ai(c),
                addr_of_mut!((*c).pos),
                addr_of!((*lead).pos),
                addr_of!((*lead).orient.fvec),
                slot,
            );
            (*c).orient = (*cur_character).orient;
        }
        settle_placed(c);
    }

    /// 0x44f5f0
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_place_at_marker(c: Ch, marker: *mut u8) {
        count(C_PLACE_AT_MARKER);
        stand_on(c, marker as *mut navpoint);
        settle_placed(c);
    }

    /// 0x44f880
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_has_line_of_sight_to_point(c: Ch, point: *mut vector3) -> bool {
        count(C_LOS_TO_POINT);
        if Character_los_enabled == 0 {
            return true;
        }
        let mut li = 0i32;
        let mut hidden = false;
        let mut eye = (*c).pos;
        eye.y += rs_char_motion_size_height(c);
        let mut ray = ray0(eye, sub(*point, eye));
        ray.radius = 0.3;
        ray.exclude_flags = 0x440;
        let mut hit = HIT0;
        char_motion_cb_raycast_draw_lists(&mut ray, &mut hit, &mut li, &mut hidden);
        hit.num_hits == 0
    }

    /// 0x44fa20
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_has_line_of_sight_to(c: Ch, target: Ch) -> bool {
        count(C_LOS_TO);
        if !char_motion_cb_living_from_handle((*target).handle).is_null() {
            let mut p = (*target).pos;
            p.y += rs_char_motion_size_height(target);
            return rs_char_motion_has_line_of_sight_to_point(c, &mut p);
        }
        rs_char_motion_has_line_of_sight_to_point(c, addr_of_mut!((*target).pos))
    }

    /// Drops a point to the floor: a ray from 2 m above it, 10 m down, through every level object.
    unsafe fn drop_to_floor(p: &mut vector3) {
        let mut ray = ray0(*p, vector3 { x: 0.0, y: -10.0, z: 0.0 });
        ray.start.y += 2.0;
        let mut hit = HIT0;
        char_motion_cb_raycast_all(&mut ray, &mut hit);
        if hit.num_hits > 0 {
            p.y = (w(p.y) + w(ray.dir.y) * w(hit.t)) as f32;
        }
    }

    /// 0x4530d0: the lean of a corpse, once (CF_HEAD_LOOK_DONE).
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_update_head_look(c: Ch) {
        count(C_UPDATE_HEAD_LOOK);
        if (*c).flags & CF_HEAD_LOOK_DONE != 0 {
            return;
        }
        (*c).flags |= CF_HEAD_LOOK_DONE;
        let species = (*(*c).info).species;
        if species == 0xce || species == 0x9f || (*c).death_move.is_null() {
            (*c).move_turn_angle = 0.0;
            return;
        }
        let ch = *((*c).instance.add(INSTANCE_CHARACTER) as *const *mut u8);
        let mut head_bone = char_motion_cb_find_mesh_tag(ch, c"BDBN-Head".as_ptr());
        if head_bone == -1 {
            head_bone = char_motion_cb_find_mesh_tag(ch, c"BDBN-Head01".as_ptr());
        }
        let mut foot_bone = char_motion_cb_find_mesh_tag(ch, c"BDBN-Foot-L".as_ptr());
        if foot_bone != -1 {
            let alt = char_motion_cb_find_mesh_tag(ch, c"BDBN-Foot-L01".as_ptr());
            if alt != -1 {
                foot_bone = alt;
            }
        } else {
            foot_bone = char_motion_cb_find_mesh_tag(ch, c"BDBN-Foot-L02".as_ptr());
        }
        if head_bone == -1 || foot_bone == -1 {
            (*c).last_orient = (*c).orient;
            return;
        }
        let duration = char_motion_cb_anim_length((*c).instance, (*(*c).death_move).anim);
        char_motion_cb_process((*c).instance, duration - 0.01);
        char_motion_cb_process((*c).instance, 0.0);
        let (mut head, mut foot) = (V0, V0);
        let mut m = M0;
        for (bone, at) in [(head_bone, &mut head), (foot_bone, &mut foot)] {
            char_motion_cb_bone_world((*c).instance, bone, addr_of_mut!((*c).orient), addr_of_mut!((*c).pos), &mut m, at);
        }
        drop_to_floor(&mut head);
        drop_to_floor(&mut foot);
        rs_char_motion_play_move(c, (*c).death_move as usize as i32, 1.0, true, true, false);
        char_motion_cb_process((*c).instance, 0.0);
        let v = sub(foot, head);
        let mut rise = v.y;
        let mut fwd = dot(v, (*c).orient.fvec);
        let mut sign = -1.0f32;
        if rise < 0.0 {
            sign = -sign;
            rise = -rise;
        }
        if fwd < 0.0 {
            sign = -sign;
            fwd = -fwd;
        }
        let lean = char_motion_cb_atan2(rise, fwd) * sign;
        const HALF_PI: f32 = 1.5707964;
        (*c).move_turn_angle = if lean > -HALF_PI && lean < HALF_PI { lean } else { 0.0 };
        if rs_char_motion_fault == 2 {
            (*c).move_turn_angle = -(*c).move_turn_angle;
        }
    }

    // ---- Sizes and distances -------------------------------------------------------------------------------------------

    /// 0x4542b0
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_size_radius(c: Ch) -> f32 {
        count(C_SIZE_RADIUS);
        if (*c).type_ == 9 {
            return char_motion_cb_boss_radius((*c).info);
        }
        radius_of((*(*c).info).size)
    }

    /// 0x4542f0: a boss's own height is computed and dropped (game bug K30).
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_size_height(c: Ch) -> f32 {
        count(C_SIZE_HEIGHT);
        if (*c).type_ == 9 {
            char_motion_cb_boss_height((*c).info);
        }
        height_of((*(*c).info).size)
    }

    static mut boss_height_on: i32 = -1;
    /// FIXED_BUILD: K30 BossHeight (not in Sum.exe).
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_shown_height(c: Ch) -> f32 {
        count(C_SHOWN_HEIGHT);
        if boss_height_on < 0 {
            boss_height_on = (char_motion_cb_ini_boss_height() != 0) as i32;
        }
        if boss_height_on != 0 && (*c).type_ == 9 {
            return char_motion_cb_boss_height((*c).info);
        }
        rs_char_motion_size_height(c)
    }

    /// 0x454330
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_distance_between_edges(c: Ch, other: Ch, flat: bool, point: i32) -> f32 {
        count(C_DISTANCE_BETWEEN_EDGES);
        if other.is_null() {
            return 999999.0;
        }
        let mut a = add((*c).pos, (*c).centre_offset);
        let mut b = add((*other).pos, (*other).centre_offset);
        if point != -1 {
            let mut m = M0;
            let bone = *(addr_of!((*(*other).info).target_points) as *const i16).wrapping_offset(point as isize);
            char_motion_cb_bone_world(
                (*other).instance,
                bone as i32,
                addr_of_mut!((*other).orient),
                addr_of_mut!((*other).pos),
                &mut m,
                &mut b,
            );
            b = add(b, (*other).centre_offset);
        }
        if flat {
            b.y = 0.0;
            a.y = 0.0;
        }
        let mut result = char_motion_cb_distance(&a, &b);
        if point == -1 {
            for p in [c, other] {
                result -= if (*p).type_ == 9 { char_motion_cb_boss_radius((*p).info) } else { radius_of((*(*p).info).size) };
            }
        }
        result
    }

    // ---- Travel orders ---------------------------------------------------------------------------------------------------

    /// 0x455e00
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_ai_travel_offset(c: Ch, offset: *const vector3) {
        count(C_AI_TRAVEL_OFFSET);
        let p = add((*c).pos, *offset);
        char_motion_cb_travel_to_xyz(ai(c), &p);
    }

    /// 0x455e70: the normalised direction is computed and not used; the order is skipped only at a raw dot product of 1.
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_walk_to_point(c: Ch, p: *const vector3, priority: i32) {
        count(C_WALK_TO_POINT);
        let mut p = *p;
        let mut dirn = sub(p, (*c).pos);
        char_motion_cb_normalize_safe(&mut dirn);
        let to_target = sub(p, (*c).pos);
        if dot(to_target, (*c).orient.fvec) != 1.0 {
            char_motion_cb_travel_to_point(ai(c), &mut p, priority);
        }
    }

    /// 0x455f50
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_ai_add_goal9(c: Ch, pos: *mut vector3, layer: i32, priority: i32, a: bool) {
        count(C_AI_ADD_GOAL9);
        if char_motion_cb_is_traveling_sub0(ai(c)) {
            char_motion_cb_go_idle(ai(c));
        }
        char_motion_cb_add_travel(ai(c), pos, layer, priority, a);
    }

    // ---- The ground ------------------------------------------------------------------------------------------------------

    /// One probe of find_ground: from 10 m above the character (2 m once it is on the ground).
    unsafe fn probe_below(c: Ch, index: i32, best_y: &mut f32, use_face: bool) -> bool {
        let mut p = (*c).pos;
        p.y += if (*c).flags & CF_ON_GROUND == 0 { 10.0 } else { 2.0 };
        rs_char_motion_probe_lobj_ground(
            (*c).flags,
            index,
            &mut p,
            best_y,
            addr_of_mut!((*c).ground_face),
            addr_of_mut!((*c).ground_lobj),
            addr_of_mut!((*c).ground_hit) as *mut vector3,
            use_face,
        )
    }

    /// 0x455fb0
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_find_ground(c: Ch) {
        count(C_FIND_GROUND);
        if (*c).flags & CF_NO_GROUND != 0 || (*c).flags & 0x1000 != 0 {
            return;
        }
        if (*c).obj_flags & 2 == 0 {
            (*c).flags &= !CF_ON_GROUND;
        }
        let mut best_y = -10000.0f32;
        let mut skip = -1i32;
        let mut list: *mut s3d_vis_set = null_mut();
        // The object it stood on.
        if (*c).ground_face != -1 && probe_below(c, (*c).ground_lobj as i32, &mut best_y, true) {
            skip = (*c).ground_lobj as i32;
        }
        if skip == -1 {
            (*c).ground_face = -1;
        }
        // The objects of its layer.
        if (*c).layer >= 0 {
            list = *(addr_of!(level_layer_ground) as *const *mut s3d_vis_set).wrapping_offset((*c).layer as isize);
            let n = if !list.is_null() { (*list).count as i32 } else { num_lobjs() };
            for i in 0..n {
                let idx = if !list.is_null() {
                    *(*list).indices.add(i as usize)
                } else {
                    let l = lobj(i);
                    if lobj_layer(l, 0) != (*c).layer && lobj_layer(l, 1) != (*c).layer {
                        continue;
                    }
                    i
                };
                if idx != skip {
                    probe_below(c, idx, &mut best_y, false);
                }
            }
        }
        // The floor objects outside the layer's list.
        if (*c).ground_face == -1 && (*c).layer >= 0 {
            best_y = -10000.0;
            for i in 0..num_lobjs() {
                if *(lobj(i).add(LOBJ_FLAGS) as *const u32) & 0x40 == 0 {
                    continue;
                }
                if !list.is_null() && (0..(*list).count as usize).any(|j| *(*list).indices.add(j) == i) {
                    continue;
                }
                if i != skip {
                    probe_below(c, i, &mut best_y, false);
                }
            }
        }
        // Everything.
        if (*c).ground_face == -1 {
            best_y = -10000.0;
            for i in 0..num_lobjs() {
                if i != skip {
                    probe_below(c, i, &mut best_y, false);
                }
            }
            if (*c).ground_face == -1 {
                return;
            }
        }
        (*c).pos.y = best_y;
        (*c).flags |= CF_ON_GROUND;
    }

    /// 0x456750 character_probe_lobj_ground
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_probe_lobj_ground(
        flags: u32,
        lobj_index: i32,
        pos: *mut vector3,
        best_y: *mut f32,
        face: *mut i16,
        lobj_out: *mut i16,
        hit_pos: *mut vector3,
        use_face: bool,
    ) -> bool {
        count(C_PROBE_LOBJ_GROUND);
        let reach = if flags & CF_ON_GROUND == 0 { -20.0 } else { -4.0 };
        let mut ray = ray0(*pos, vector3 { x: 0.0, y: reach, z: 0.0 });
        if use_face {
            ray.flags = 2;
            ray.face = lobj_faces(lobj_index).wrapping_add((*face as i32).wrapping_mul(20) as u32);
        }
        let mut hit = HIT0;
        char_motion_cb_raycast(lobj_index, &mut ray, &mut hit);
        if hit.num_hits <= 0 {
            return false;
        }
        let hy = (w(ray.dir.y) * w(hit.t) + w((*pos).y)) as f32;
        if hy > *best_y {
            *best_y = hy;
            *lobj_out = hit.face as i16;
            *face = face_index(hit.face_ptr, lobj_faces(*lobj_out as i32));
            *hit_pos = hit.pos;
        }
        true
    }

    /// 0x4568e0
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_update_layer(c: Ch) {
        count(C_UPDATE_LAYER);
        if (*c).ground_face != -1 {
            (*c).layer = if (*c).ground_lobj == -1 { -1 } else { char_motion_cb_lobj_get_layer((*c).ground_lobj as i32) };
            if (*c).layer == -1 {
                (*c).layer = 0;
                char_motion_cb_layer_error((*c).ground_lobj as i32); // the endless DebugError loop: does not return
            }
        }
    }

    /// 0x4569c0
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_find_overlap(c: Ch, mv: *mut vector3, _unused: i32, relative: bool) -> bool {
        count(C_FIND_OVERLAP);
        if (*c).flags & (0x20 | CF_SUMMONLIKE | 0x400) != 0 {
            return false;
        }
        if rs_char_motion_get_698(c) < 0.001 {
            return false;
        }
        let mut p = *mv;
        if relative {
            p = add(p, (*c).pos);
        }
        let r_self = rs_char_motion_size_radius(c);
        let top = rs_char_motion_size_height(c) + p.y;
        let end = addr_of_mut!(living_list);
        let mut next = (*end).live_next;
        while next != end {
            let o = next;
            next = (*o).live_next;
            if (*o).flags & 0x20 != 0 || o == c {
                continue;
            }
            let mut rc = rs_char_motion_size_radius(o);
            let mut r = r_self;
            if (*c).team == (*o).team {
                r = r_self * 0.75;
                rc *= 0.75;
            }
            let op = (*o).pos;
            if w(p.x) - w(r) < w(rc) + w(op.x)
                && w(p.x) + w(r) > w(op.x) - w(rc)
                && w(p.z) - w(r) < w(rc) + w(op.z)
                && w(p.z) + w(r) > w(op.z) - w(rc)
                && w(rs_char_motion_size_height(o)) + w(op.y) > w(p.y)
                && top > op.y
            {
                let dx = p.x - op.x;
                let dz = p.z - op.z;
                let reach = r + rc;
                if w(dx) * w(dx) + w(dz) * w(dz) < w(reach) * w(reach) {
                    if relative {
                        let mut step = sub(p, op);
                        step.y = 0.0;
                        if char_motion_cb_is_zero(&step) != 0 {
                            return false;
                        }
                        char_motion_cb_normalize(&mut step);
                        step = scale(step, reach);
                        *mv = sub(add(op, step), (*c).pos);
                        return false;
                    }
                    return true;
                }
            }
        }
        false
    }

    // ---- Speeds and the locomotion blend -----------------------------------------------------------------------------------

    /// 0x456ed0
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_anim_speed_at_blend(c: Ch, blend: f32) -> f32 {
        count(C_ANIM_SPEED_AT_BLEND);
        let old = (*c).loco_blend;
        if blend != old {
            (*c).loco_blend = blend;
            rs_char_motion_update_locomotion_anim(c);
        }
        let mut v = V0;
        char_motion_cb_sum_root_velocity((*c).instance, &mut v);
        let speed = len(v);
        if blend != old {
            (*c).loco_blend = old;
            rs_char_motion_update_locomotion_anim(c);
        }
        speed
    }

    /// 0x456f80
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_get_698(c: Ch) -> f32 {
        count(C_GET_698);
        if rs_char_motion_ai_suspended(c) {
            return 0.0;
        }
        (*c).forward_speed
    }

    /// 0x456fb0
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_get_forward_velocity(c: Ch, out: *mut vector3) {
        count(C_GET_FORWARD_VELOCITY);
        *out = if rs_char_motion_ai_suspended(c) { V0 } else { scale((*c).orient.fvec, (*c).forward_speed) };
    }

    /// 0x457060
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_get_speed(c: Ch) -> f32 {
        count(C_GET_SPEED);
        if rs_char_motion_ai_suspended(c) {
            return 0.0;
        }
        len((*c).velocity)
    }

    /// 0x4570d0
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_set_6ac(c: Ch, v: f32) {
        count(C_SET_6AC);
        (*c).target_speed = v;
    }

    /// 0x4570f0
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_boss_anim_remap_in(c: Ch, anims: *mut i32) {
        count(C_REMAP_IN);
        if (*c).type_ == 9 {
            char_motion_cb_boss_remap_in(c, anims);
        }
    }

    /// 0x457120
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_boss_anim_remap_out(c: Ch, anims: *mut i32) {
        count(C_REMAP_OUT);
        if (*c).type_ == 9 {
            char_motion_cb_boss_remap_out(c, anims);
        }
    }

    /// 0x45a120
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_update_locomotion_anim(c: Ch) {
        count(C_UPDATE_LOCOMOTION_ANIM);
        if (*c).flags & CF_HIDDEN != 0 {
            return;
        }
        char_motion_cb_clear_state_anims((*c).instance);
        if char_motion_cb_is_mode(ai(c), AI_STATE_DISABLED, 0x2d) || char_motion_cb_is_mode(ai(c), AI_STATE_DISABLED, 0x2e) {
            let lie = (*c).loco_anims[LOCO_TRIPPED_LIEDOWN];
            if lie != -1 {
                char_motion_cb_set_state_weight((*c).instance, lie, 1.0);
            }
            return;
        }
        let a = |i: usize| (*c).loco_anims[i];
        let (stand, combat, walk, running, idle);
        if (*c).flags & 0x400 != 0 {
            combat = a(LOCO_CLOAKED_READY);
            walk = a(LOCO_CLOAKED_SNEAK);
            stand = a(LOCO_READY);
            idle = combat;
            running = -1;
        } else if char_motion_cb_is_badly_hurt(c) {
            stand = a(LOCO_STAND_HURT);
            combat = a(LOCO_READY_HURT);
            if (*c).flags & CF_COMBAT_READY != 0 {
                walk = a(LOCO_WALK_HURT);
                running = a(LOCO_RUN_HURT);
                idle = combat;
            } else {
                walk = a(LOCO_NORM_WALK_HURT);
                running = a(LOCO_NORM_RUN_HURT);
                idle = stand;
            }
        } else {
            stand = a(LOCO_STAND);
            combat = a(LOCO_READY);
            if (*c).flags & CF_COMBAT_READY != 0 {
                walk = a(LOCO_WALK);
                running = a(LOCO_RUN);
                idle = combat;
            } else {
                walk = a(LOCO_NORM_WALK);
                running = a(LOCO_NORM_RUN);
                idle = stand;
            }
        }
        if char_motion_cb_is_mode(ai(c), AI_STATE_HIDING, -1) {
            let hide = a(LOCO_HIDE_READY);
            if hide != -1 {
                char_motion_cb_set_state_weight((*c).instance, hide, 1.0 - (*c).stance_blend);
                char_motion_cb_set_state_weight((*c).instance, combat, (*c).stance_blend);
            }
            return;
        }
        (*c).walk_speed = char_motion_cb_anim_root_speed((*c).instance, walk);
        (*c).run_speed = if running < 0 { (*c).walk_speed } else { char_motion_cb_anim_root_speed((*c).instance, running) };
        let blend = (*c).loco_blend;
        let pair = |a0: i32, w0: f32, a1: i32, w1: f32| loco_blend_set { count: 2, anim: [a0, a1], weight: [w0, w1] };
        let single = |a0: i32| loco_blend_set { count: 1, anim: [a0, 0], weight: [1.0, 0.0] };
        let mut mix = if blend < 0.0005 {
            if char_motion_cb_is_combat_e_or_sneak_attack(ai(c)) && stand != combat {
                pair(stand, (*c).stance_blend, combat, 1.0 - (*c).stance_blend)
            } else {
                single(idle)
            }
        } else if running < 0 {
            if blend > 1.0 {
                char_motion_cb_print_blend(addr_of!((*c).name) as *const i8, blend);
            }
            pair(idle, 1.0 - blend, walk, blend)
        } else if blend < 0.5 {
            pair(idle, (1.0 - w(blend) * 2.0) as f32, walk, blend * 2.0)
        } else if blend < 1.0 {
            let t = (w(blend) - 0.5) * 2.0;
            pair(walk, (1.0 - t) as f32, running, t as f32)
        } else {
            single(running)
        };
        let m = addr_of_mut!(mix);
        let rider = rs_char_motion_get_rider(c);
        if !rider.is_null() {
            rs_char_motion_boss_anim_remap_in(rider, m as *mut i32);
        }
        rs_char_motion_boss_anim_remap_out(c, m as *mut i32);
        let mut i = 0isize;
        while (i as i32) < (*m).count {
            let anim = *(addr_of!((*m).anim) as *const i32).wrapping_offset(i);
            let weight = *(addr_of!((*m).weight) as *const f32).wrapping_offset(i);
            char_motion_cb_set_state_weight((*c).instance, anim, weight);
            i += 1;
        }
    }

    /// 0x45a6e0
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_set_locomotion_speed(c: Ch, speed: f32) {
        count(C_SET_LOCOMOTION_SPEED);
        (*c).loco_blend = blend_of_speed(speed, (*c).walk_speed, (*c).run_speed);
        if rs_char_motion_fault == 1 {
            (*c).loco_blend *= 0.98;
        }
    }

    /// 0x45a840
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_stopping_distance(c: Ch, out_vel: *mut vector3) -> f32 {
        count(C_STOPPING_DISTANCE);
        if (*c).speed_scale == 0.0 {
            return 0.0;
        }
        let rate = (*c).slowdown_rate * (*c).speed_scale;
        let mut v = V0;
        char_motion_cb_root_velocity((*c).instance, &mut v);
        let l = len(v);
        let d = (w(l) * w(l) / (w(rate) * 2.0)) as f32;
        if !out_vel.is_null() {
            *out_vel = v;
        }
        d
    }

    /// The acceleration towards a speed: the char_info's speed-up rate, or the character's slow-down rate.
    #[inline(always)]
    unsafe fn rate_towards(c: Ch, up: bool) -> f32 {
        if up {
            (*(*c).info).speedup_rate * (*c).speed_scale
        } else {
            -(*c).slowdown_rate * (*c).speed_scale
        }
    }

    /// 0x45a930
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_distance_to_reach_blend(c: Ch, blend: f32) -> f32 {
        count(C_DISTANCE_TO_REACH_BLEND);
        let mut v = V0;
        char_motion_cb_root_velocity((*c).instance, &mut v);
        let now = len(v);
        let want = rs_char_motion_anim_speed_at_blend(c, blend);
        distance_to_speed(now, want, rate_towards(c, want > now))
    }

    /// 0x45aa20
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_distance_to_reach_speed(c: Ch, speed: f32) -> f32 {
        count(C_DISTANCE_TO_REACH_SPEED);
        let mut v = V0;
        char_motion_cb_root_velocity((*c).instance, &mut v);
        let now = len(v);
        distance_to_speed(now, speed, rate_towards(c, speed > now))
    }

    // ---- The step ----------------------------------------------------------------------------------------------------------

    /// 0x45ab00: true when the move was changed.
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_clip_move_to_navmesh(c: Ch, mv: *mut vector3) -> bool {
        count(C_CLIP_MOVE);
        if (*c).flags & 0x1000 != 0 {
            return false;
        }
        let pos = addr_of_mut!((*c).pos);
        let k = c; // the closures' own copy of the pointer
        let size = || (*(*k).info).size;
        let navigable = |p: &vector3| char_motion_cb_pf_navigable(p, size(), (*k).layer);
        let nearest = |p: &mut vector3| char_motion_cb_pf_nearest(p, size(), (*k).layer);
        let slide = |from: *const vector3, to: &vector3, out: &mut vector3| char_motion_cb_pf_slide(from, to, out, size(), (*k).layer);
        let mut moved = false;
        let mut slid = V0;
        let target = add(*pos, *mv);
        if (*(*c).info).flags & 4 != 0 && (*(*c).info).head_bone != -1 {
            let mut m = M0;
            let mut bone_pos = V0;
            let last = addr_of_mut!((*c).last_orient);
            char_motion_cb_bone_world((*c).instance, (*(*c).info).head_bone, last, pos, &mut m, &mut bone_pos);
            let bone_ok = navigable(&bone_pos);
            let ahead = add(target, *mv);
            if slide(pos, &ahead, &mut slid) {
                *mv = sub(slid, *pos);
                moved = true;
                if !navigable(&slid) {
                    nearest(&mut slid);
                    *mv = sub(slid, *pos);
                }
            }
            if bone_ok {
                let mut step = add(*pos, *mv);
                let (mut bone_target, mut bone_slid) = (V0, V0);
                let orient = addr_of_mut!((*c).orient);
                char_motion_cb_bone_world((*c).instance, (*(*c).info).head_bone, orient, &mut step, &mut m, &mut bone_target);
                if slide(&bone_pos, &bone_target, &mut bone_slid) {
                    moved = true;
                    let fixed = add(sub(bone_slid, bone_target), *mv);
                    let dest = add(*pos, fixed);
                    let mut slid3 = V0;
                    if !slide(pos, &dest, &mut slid3) {
                        let check = add(fixed, *pos);
                        if navigable(&check) {
                            *mv = fixed;
                        }
                    }
                }
            }
        } else if slide(pos, &target, &mut slid) {
            let d = sub(slid, *pos);
            moved = true;
            let mut end = add(d, *pos);
            if !navigable(&end) {
                nearest(&mut end);
                *mv = sub(end, *pos);
            } else {
                *mv = d;
            }
        } else {
            let mut p = target;
            if nearest(&mut p) {
                moved = true;
                *mv = sub(p, *pos);
            }
        }
        moved
    }

    /// 0x45c340
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_ai_move_frame(c: Ch, unused: i32, plane_normal: *mut vector3) -> i32 {
        count(C_AI_MOVE_FRAME);
        let mut v = V0;
        char_motion_cb_sum_root_velocity((*c).instance, &mut v);
        let up = (*(*c).info).speedup_rate;
        let speed = ease_speed(len(v), (*c).target_speed, up, (*c).slowdown_rate, (*c).speed_scale, (*c).frametime);
        (*c).slowdown_rate = (*(*c).info).slowdown_rate;
        rs_char_motion_set_locomotion_speed(c, speed);
        rs_char_motion_update_locomotion_anim(c);
        let mut delta = V0;
        char_motion_cb_motion_delta((*c).instance, (*c).frametime, &mut delta);
        (*c).forward_speed = speed;
        let orient = addr_of_mut!((*c).orient);
        char_motion_cb_unrotate(&mut delta, orient);
        let mut q = quaternion { x: 0.0, y: 0.0, z: 0.0, w: 0.0 };
        char_motion_cb_turn_delta((*c).instance, (*c).frametime, &mut q);
        let (mut p, mut b, mut h) = (0.0f32, 0.0f32, 0.0f32);
        char_motion_cb_extract_angles(orient, &mut p, &mut b, &mut h);
        char_motion_cb_set_from_angles(orient, 0.0, 0.0, h + q.w);
        let mut offset = V0;
        char_motion_cb_root_offset((*c).instance, (*c).frametime, &mut offset);
        (*c).centre_offset = offset;
        char_motion_cb_unrotate(addr_of_mut!((*c).centre_offset), orient);
        (*c).centre_offset.y = 0.0;
        if !plane_normal.is_null() {
            let n = *plane_normal;
            let t = add(delta, (*c).centre_offset);
            delta = sub(scale(n, dot(t, n)), (*c).centre_offset);
        }
        let mut ret = 0;
        if rs_char_motion_find_overlap(c, &mut delta, unused, true) {
            ret = -3;
        }
        if ret == 0 && (char_motion_cb_is_zero(&delta) == 0 || (*(*c).info).flags & 4 != 0) {
            rs_char_motion_clip_move_to_navmesh(c, &mut delta);
            let dest = add((*c).pos, delta);
            (*c).layer = char_motion_cb_pf_trace(addr_of!((*c).pos), (*c).layer, &dest);
            (*c).pos = add((*c).pos, delta);
        }
        let mut dist = 0.0f32;
        if char_motion_cb_is_zero(&delta) == 0 {
            (*c).velocity = div(delta, (*c).frametime);
            dist = len(delta);
        } else {
            (*c).velocity = V0;
        }
        if (*c).flags & CF_SUMMONLIKE != 0 {
            ret = -4;
        }
        let reground = if dist > 0.01 {
            (char_motion_cb_locally_controlled(c) && (*c).obj_flags & 2 != 0) || (*c).ai.flags & 8 != 0
        } else {
            (*c).obj_flags & 8 == 0 && (*c).obj_flags & 2 != 0
        };
        if reground {
            rs_char_motion_find_ground(c);
        }
        char_motion_cb_update_regen_and_status(c);
        (*c).frametime = 0.0;
        ret
    }

    /// 0x45ccb0 character_update_render_flag
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_update_render_flag(c: Ch) {
        count(C_UPDATE_RENDER_FLAG);
        if (*c).flags & 0x40000 != 0 || !(*c).start_navpoint.is_null() {
            (*c).obj_flags &= !1;
        } else {
            (*c).obj_flags |= 4;
        }
    }

    /// Turns the character about its own right vector.
    unsafe fn lean_by(c: Ch, angle: f32) {
        let mut m = M0;
        char_motion_cb_set_from_axis_angle(&mut m, addr_of!((*c).orient.rvec), angle);
        let mut r = M0;
        char_motion_cb_mul(&mut r, &m, addr_of!((*c).orient));
        (*c).orient = r;
    }
    /// A timer counted down by the frame, not below 0 (a NaN stays).
    #[inline(always)]
    unsafe fn count_down(t: *mut f32) {
        *t -= reported_frametime;
        if *t < 0.0 {
            *t = 0.0;
        }
    }

    /// 0x45cd00: the frame of a dying or dead character.
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_move_frame(c: Ch) {
        count(C_MOVE_FRAME);
        let mut left = 0.0f32;
        if !(*c).death_move.is_null() {
            left = char_motion_cb_anim_time_left((*c).instance, (*(*c).death_move).anim);
        }
        rs_char_motion_update_head_look(c);
        char_motion_cb_process_anim(c, reported_frametime);
        if !(*c).instance.is_null() && !(*c).death_move.is_null() {
            if left > 0.0001 {
                let l1 = char_motion_cb_anim_length((*c).instance, (*(*c).death_move).anim);
                let angle = (*c).move_turn_angle;
                let l2 = char_motion_cb_anim_length((*c).instance, (*(*c).death_move).anim);
                let frac = ((w(l1) - w(left)) * w(angle) / w(l2)) as f32;
                let step = frac - (*c).move_turn_applied;
                (*c).move_turn_applied = frac;
                lean_by(c, step);
            } else if (*c).move_turn_applied != (*c).move_turn_angle {
                let step = (*c).move_turn_angle - (*c).move_turn_applied;
                (*c).move_turn_applied = (*c).move_turn_angle;
                lean_by(c, step);
            }
        }
        if (*c).flags & 0x8000 != 0 && left < 0.0001 {
            if (*c).move_fx != -1 {
                let fx = char_motion_cb_obj_from_handle((*c).move_fx);
                if fx.is_null() || char_motion_cb_effect_time_left(fx) < 0.0001 {
                    rs_char_motion_update_render_flag(c);
                } else {
                    (*c).obj_flags &= !1;
                    char_motion_cb_clear_action_anims((*c).instance);
                    char_motion_cb_clear_state_anims((*c).instance);
                }
            } else {
                rs_char_motion_update_render_flag(c);
            }
            count_down(addr_of_mut!((*c).hp_text_timer));
            count_down(addr_of_mut!((*c).pos_mod_text_timer));
            count_down(addr_of_mut!((*c).float_text_scale));
            return;
        }
        char_motion_cb_update_regen_and_status(c);
        let mut mv = V0;
        char_motion_cb_motion_delta((*c).instance, reported_frametime, &mut mv);
        char_motion_cb_unrotate(&mut mv, addr_of!((*c).orient));
        if left > 0.0001 {
            rs_char_motion_clip_move_to_navmesh(c, &mut mv);
            let dest = add((*c).pos, mv);
            (*c).layer = char_motion_cb_pf_trace(addr_of!((*c).pos), (*c).layer, &dest);
        } else {
            if (*c).flags & 0x40000 != 0 && matches!((*(*c).info).species, 0xbd | 0xbe | 0xcc) {
                (*c).obj_flags &= !1;
            }
            mv = V0;
        }
        (*c).pos = add((*c).pos, mv);
        if len(mv) > 0.1 {
            rs_char_motion_find_ground(c);
        }
    }

    // ---- Footsteps ---------------------------------------------------------------------------------------------------------

    /// 0x45d4c0
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_find_foot_bones(c: Ch) {
        count(C_FIND_FOOT_BONES);
        let ch = || *((*c).instance.add(INSTANCE_CHARACTER) as *const *mut u8);
        let left = char_motion_cb_find_mesh_tag(ch(), c"BDBN-Foot-L".as_ptr());
        let right = char_motion_cb_find_mesh_tag(ch(), c"BDBN-Foot-R".as_ptr());
        (*c).foot_tag_l = left as i16;
        (*c).foot_tag_r = right as i16;
    }

    /// 0x45d540
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_play_footstep(c: Ch, at: *mut vector3, left_foot: bool) {
        count(C_PLAY_FOOTSTEP);
        let surface = char_motion_cb_face_surface((*c).ground_lobj as i32, (*c).ground_face as i32);
        let info = (*c).info;
        let sounds = if left_foot { addr_of!((*info).footstep_sounds_a) } else { addr_of!((*info).footstep_sounds_b) } as *const i32;
        let mut sample = -1;
        let sets = (*info).num_footstep_sets as i32;
        if sets == 1 {
            sample = *sounds.wrapping_offset(surface as isize);
        } else if sets > 1 {
            let set = char_motion_cb_rand() % sets;
            sample = *sounds.wrapping_offset(set as isize * 5 + surface as isize);
        }
        if sample >= 0 {
            let h = char_motion_cb_sound_play_3d_at(sample, at);
            if h >= 0 {
                let mut frequency = 0u32; // settled (RUST_OBJECTS / SETTLE_UNINIT): a failed query does not write it
                char_motion_cb_snd_get_frequency(h, &mut frequency);
                let f = frequency as f32;
                let low = if rs_char_motion_fault == 3 { 0.8 } else { 0.9 };
                char_motion_cb_snd_set_frequency(h, cvtt(char_motion_cb_frand_range(f * low, f) as f64));
            } else if exp_repro_virtual != 0 {
                char_motion_cb_rand(); // FIXED_BUILD: repeatable runs
            }
        }
    }

    /// 0x45d690
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_update_footsteps(c: Ch) {
        count(C_UPDATE_FOOTSTEPS);
        for (tag, name, left) in [((*c).foot_tag_l, c"left-foot", true), ((*c).foot_tag_r, c"right-foot", false)] {
            if tag == -1 {
                continue;
            }
            let mut p = V0;
            let mut value = 0;
            char_motion_cb_tag_pos((*c).instance, &mut p, &mut value, tag as i32);
            let mut at = add(p, (*c).pos);
            if char_motion_cb_trigger_hit((*c).instance, name.as_ptr()) {
                rs_char_motion_play_footstep(c, &mut at, left);
                return;
            }
        }
    }

    // ---- Moves -------------------------------------------------------------------------------------------------------------

    /// 0x45d830
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_get_attack_range(c: Ch, out: *mut f32) -> bool {
        count(C_GET_ATTACK_RANGE);
        if (*c).type_ == 9 {
            return char_motion_cb_boss_attack_range(c, out);
        }
        let style = char_motion_cb_get_combat_style(ai(c));
        if !((*c).type_ == 7 && (*c).ai.flags & AI_FLAG_PLAYER_CONTROL != 0)
            && (*c).ai.flags & 0x80 == 0
            && !char_motion_cb_has_status(c, STATUS_SILENCE)
            && (style == 4 || style == 5)
        {
            let ratio = ((*c).ap as Wide / char_motion_cb_get_max_stat(c, 1) as Wide) as f32;
            if ((*c).type_ == 7 && ratio > 0.25) || ((*c).type_ != 7 && ratio > 0.05) {
                *out = 8.0;
                return true;
            }
        }
        let wpn = (*c).equipment[5];
        if !wpn.is_null() && (*(*wpn).type_).kind == 0 {
            let weapon = ItemType::weapon((*wpn).type_);
            if char_motion_cb_weapon_is_ranged(weapon) {
                *out = (*weapon).attack_radius;
                return true;
            }
        }
        false
    }

    /// 0x45dd80 character_start_move_fade
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_start_move_fade(c: Ch, mv: i32) {
        count(C_START_MOVE_FADE);
        for i in 0..MAX_MOVE_FADES {
            let f = addr_of_mut!(move_fades[i]);
            if (*f).handle == -1 {
                (*f).handle = (*c).handle;
                (*f).move_ = mv;
                let cur = rs_char_motion_get_current_move(c);
                let dur = char_motion_cb_anim_length((*c).instance, (*cur).anim);
                (*f).rate = 0.5 / dur;
                break;
            }
        }
    }

    /// 0x460f20: starts a move; its serial, or -1.
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_play_move(
        c: Ch,
        m: i32,
        speed: f32,
        keep: bool,
        clear_actions: bool,
        mut held: bool,
    ) -> i32 {
        count(C_PLAY_MOVE);
        if m == 0 {
            return -1;
        }
        let mv = m as isize as *mut move_info;
        if (*mv).anim == -1 {
            return -1;
        }
        if char_motion_cb_is_combat_e_or_sneak_attack(ai(c)) && (*c).ai.emerge_move != -1 {
            return -1;
        }
        let now = rs_char_motion_get_current_move(c);
        if !keep {
            if !now.is_null() && rs_char_motion_move_has_trigger(c, 9) && rs_char_motion_move_trigger_time_left(c, 9) <= 0.0001 {
                return -1;
            }
            char_motion_cb_fx_remove_missiles_from((*c).cur_anim);
        }
        if clear_actions {
            char_motion_cb_clear_action_anims((*c).instance);
        }
        (*c).cur_move = mv;
        (*c).move_start_time = session_time();
        move_play_serial = move_play_serial.wrapping_add(1);
        if move_play_serial < 0 {
            move_play_serial = 0;
        }
        (*c).cur_anim = move_play_serial;
        (*c).trigger_latch = [0; 3];
        if (*mv).category == 6 {
            // The species that stay as a corpse effect.
            #[rustfmt::skip]
            let stays = matches!((*(*c).info).species, 0x4 | 0x8 | 0x9 | 0x45 | 0x57 | 0x58 | 0x59 | 0x5a | 0x90 | 0x95 | 0x9f
                                 | 0xa4 | 0xb0 | 0xb9 | 0xba | 0xc0 | 0xca | 0xcb | 0xcc | 0xcd | 0xce);
            if stays {
                (*c).flags |= 0x8000;
            }
            held = true;
        }
        char_motion_cb_start_anim((*c).instance, (*mv).anim, speed, held, 1.0);
        char_motion_cb_process((*c).instance, 0.0);
        if (*mv).sound.handle != -1 && game_flags & GF_CUTSCENE == 0 {
            if char_motion_cb_snd_is_playing((*c).move_sound) {
                char_motion_cb_snd_stop_fade((*c).move_sound, 100);
            }
            (*c).move_sound = char_motion_cb_sound_play_3d_at((*mv).sound.handle, addr_of!((*c).pos));
        }
        if !(*mv).effect.is_null() {
            let fx = if (*(*c).cur_move).category == 6 && matches!((*(*c).info).species, 0x57..=0x5a) {
                let mut pt = (*c).pos;
                pt.y += 0.77;
                char_motion_cb_fx_add((*mv).effect, &pt, addr_of!((*c).orient))
            } else {
                char_motion_cb_fx_attach((*mv).effect, (*c).handle)
            };
            if fx != -1 && (*(*c).cur_move).category == 6 && ((*c).move_fx == -1 || char_motion_cb_fx_is_finished((*c).move_fx)) {
                (*c).move_fx = fx;
            }
        }
        (*c).cur_anim
    }

    /// 0x461370: bosses have no flinch moves (category 4).
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_find_move(c: Ch, category: i32, id: i32) -> *mut move_info {
        count(C_FIND_MOVE);
        if category == 4 && (*c).type_ == 9 {
            return null_mut();
        }
        char_motion_cb_find_move((*c).info, category, id)
    }

    /// 0x4613b0
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_find_move_alt(c: Ch, category: i32, id: i32) -> *mut move_info {
        count(C_FIND_MOVE_ALT);
        if category == 4 && (*c).type_ == 9 {
            return null_mut();
        }
        char_motion_cb_find_move_alt((*c).info, category, id)
    }

    /// 0x4613f0
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_move_progress(c: Ch, anim: i32) -> f32 {
        count(C_MOVE_PROGRESS);
        let mut t = 0.0f32;
        if !rs_char_motion_move_playing(c, anim, &mut t) {
            return 1.0;
        }
        let l = char_motion_cb_anim_length((*c).instance, (*(*c).cur_move).anim);
        ((w(l) - w(t)) / w(l)) as f32
    }

    /// 0x461450
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_move_playing(c: Ch, anim: i32, t: *mut f32) -> bool {
        count(C_MOVE_PLAYING);
        if anim == -1 || anim != (*c).cur_anim {
            return false;
        }
        let rem = char_motion_cb_anim_time_left((*c).instance, (*(*c).cur_move).anim);
        if !t.is_null() {
            *t = rem;
        }
        if rem < 0.0001 {
            (*c).cur_anim = -1;
            return false;
        }
        true
    }

    /// 0x4614d0
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_move_finished(c: Ch, anim: i32) -> bool {
        count(C_MOVE_FINISHED);
        !rs_char_motion_move_playing(c, anim, null_mut())
    }

    /// 0x461500
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_get_current_move(c: Ch) -> *mut move_info {
        count(C_GET_CURRENT_MOVE);
        if rs_char_motion_move_playing(c, (*c).cur_anim, null_mut()) {
            return (*c).cur_move;
        }
        null_mut()
    }

    /// 0x461540: a random "talk*" move, as an int (D303), 0 for none.
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_pick_talk_move(c: Ch) -> i32 {
        count(C_PICK_TALK_MOVE);
        let talks = |m: *mut move_info| _strnicmp((*m).action as *const c_char, c"talk".as_ptr(), 4) == 0;
        let mut first: *mut move_info = null_mut();
        let mut n = 0;
        let mut m = (*(*c).info).moves[8] as *mut move_info;
        while !m.is_null() {
            if talks(m) {
                if first.is_null() {
                    first = m;
                }
                n += 1;
            }
            m = (*m).next;
        }
        if n == 0 {
            return 0;
        }
        if n == 1 {
            return first as usize as i32;
        }
        let mut pick = char_motion_cb_rand() % n;
        m = first;
        while !m.is_null() {
            if talks(m) {
                if pick == 0 {
                    return m as usize as i32;
                }
                pick -= 1;
            }
            m = (*m).next;
        }
        0
    }

    /// The index of a trigger in the current move (not checked for NULL), or 3.
    #[inline(always)]
    unsafe fn find_trigger(c: Ch, id: i32) -> usize {
        let mut i = 0;
        while i < 3 && trig((*c).cur_move, i).id != id {
            i += 1;
        }
        i
    }

    /// 0x461620
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_move_has_trigger(c: Ch, id: i32) -> bool {
        count(C_MOVE_HAS_TRIGGER);
        find_trigger(c, id) < 3
    }

    /// 0x461670
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_move_trigger_time_left(c: Ch, id: i32) -> f32 {
        count(C_MOVE_TRIGGER_TIME_LEFT);
        if !(*c).cur_move.is_null() {
            let i = find_trigger(c, id);
            if i < 3 {
                return (w(trig((*c).cur_move, i).time) - (w(session_time()) - w((*c).move_start_time))) as f32;
            }
        }
        0.0
    }

    /// 0x4616f0
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_move_trigger_mark(c: Ch, id: i32) {
        count(C_MOVE_TRIGGER_MARK);
        let i = find_trigger(c, id);
        if i < 3 {
            (*c).trigger_latch[i] = 1;
        }
    }

    /// 0x461740
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_move_trigger_fired(c: Ch, id: i32, _latch: bool) -> i32 {
        count(C_MOVE_TRIGGER_FIRED);
        if (*c).cur_move.is_null() {
            return -1;
        }
        let i = find_trigger(c, id);
        if i == 3 {
            return -1;
        }
        if (*c).trigger_latch[i] == 0 && rs_char_motion_move_trigger_time_left(c, id) <= 0.0001 {
            (*c).trigger_latch[i] = 1;
            return 1;
        }
        0
    }

    /// 0x461840
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_get_move_effect(c: Ch) -> i32 {
        count(C_GET_MOVE_EFFECT);
        (*c).move_fx
    }

    /// 0x462200
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_set_ai_active(c: Ch, on: i32) {
        count(C_SET_AI_ACTIVE);
        if on != 0 {
            (*c).obj_flags |= 1;
            (*c).flags &= !0x20;
            char_motion_cb_go_idle(ai(c));
        } else {
            (*c).obj_flags &= !1;
            (*c).flags |= 0x20;
            char_motion_cb_go_inactive(ai(c));
        }
    }

    /// 0x462260
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_set_speed_scale(c: Ch, speed: f32, walk: bool) {
        count(C_SET_SPEED_SCALE);
        (*c).speed_scale = if speed < 0.0 { (*c).run_speed } else { speed };
        if walk {
            (*c).flags |= 0x200;
        } else {
            (*c).flags &= !0x200;
        }
    }

    /// 0x4622b0
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_get_move_fade_alpha(c: Ch) -> u8 {
        count(C_GET_MOVE_FADE_ALPHA);
        let mut alpha = *(*c).instance.add(INSTANCE_UNKB4);
        for i in 0..MAX_MOVE_FADES {
            let f = addr_of_mut!(move_fades[i]);
            if (*f).handle == (*c).handle {
                let t = rs_char_motion_move_progress(c, (*f).move_);
                if t >= 1.0 {
                    (*f).handle = -1;
                    return alpha;
                }
                let rate = (*f).rate;
                let end = 1.0 - rate;
                #[allow(clippy::unnecessary_cast)]
                let fade = |d: Wide| cvtt((d * 255.0 / w(rate)) as f64) as u8;
                alpha = if t < rate {
                    fade(w(rate) - w(t))
                } else if t > end {
                    fade(w(t) - w(end))
                } else {
                    0
                };
            }
        }
        alpha
    }

    // ---- Mounts, and the AI's state ------------------------------------------------------------------------------------------

    unsafe fn linked(c: Ch, flag: u32) -> Ch {
        let o = char_motion_cb_living_from_handle((*c).mount_link);
        if !o.is_null() && (*o).mount_flags & flag != 0 {
            return o;
        }
        null_mut()
    }
    /// 0x462d20
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_get_mount(c: Ch) -> Ch {
        count(C_GET_MOUNT);
        linked(c, 2)
    }
    /// 0x462d40
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_get_rider(c: Ch) -> Ch {
        count(C_GET_RIDER);
        linked(c, 1)
    }
    /// 0x462d60
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_is_mount(c: Ch) -> bool {
        count(C_IS_MOUNT);
        (*c).mount_flags & 2 != 0
    }
    /// 0x462d70
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_is_rider(c: Ch) -> bool {
        count(C_IS_RIDER);
        (*c).mount_flags & 1 != 0
    }

    /// 0x462de0
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_ai_suspended(c: Ch) -> bool {
        count(C_AI_SUSPENDED);
        if Ai_paused != 0 && (*c).ai.flags & AI_FLAG_PLAYER_CONTROL == 0 {
            return true;
        }
        !char_motion_cb_conversation_is_idle()
            && ((char_motion_cb_is_mode(ai(c), AI_STATE_COMBAT, -1) && !char_motion_cb_is_mode(ai(c), AI_STATE_COMBAT, 0xe))
                || (*c).type_ == 5)
    }

    /// 0x462e40
    #[no_mangle]
    pub unsafe extern "C" fn rs_char_motion_is_moving(c: Ch) -> i32 {
        count(C_IS_MOVING);
        if char_motion_cb_is_traveling_sub0(ai(c))
            || char_motion_cb_is_traveling_sub1(ai(c))
            || char_motion_cb_goal_find(ai(c), 1, 9, 0x6c) != -1
        {
            return 1;
        }
        // Not below 0.1: a NaN velocity counts as moving.
        !(len_sq((*c).velocity) < 0.1) as i32
    }
}
