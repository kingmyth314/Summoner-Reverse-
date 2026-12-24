//! The constructors' and destructors' bodies (the statements the C++ writes in them). What the compiler adds around
//! a body (the base classes' and the members' constructors or destructors, the vtable stores) stays in the public
//! C++ constructor (modern/rust_object_life.cpp), as helper_a's device 1 does: so a Rust export here is called
//! after the bases and members are built, with the object's own vtable in place, exactly where the C++ body ran.
//! Empty bodies are exports that only count.

use super::lay::*;
use super::*;
use core::ffi::{c_char, c_int};
use core::ptr::{null_mut, write_bytes};

// ---- the byte offsets (64-bit; the same numbers are static_asserts in engine/rust/object_life_rust.h) ----------
const CONV_LEVEL: usize = 0x450;
const CONV_TOPIC_LIST: usize = 0x460;
const CONV_FREE: usize = 0x478;
const CONV_ENTRIES: usize = 0x490;
const CTE_SIZE: usize = 0x18;
const CTE_NEXT: usize = 0x0;
const CTE_PREV: usize = 0x8;
const CC_STATE: usize = 0xc;
const CC_ACTIVE: usize = 0xd8;
const CC_FREE: usize = 0x100;
const CC_SLOTS: usize = 0x128;
const CSL_SIZE: usize = 0x28;
const CSL_NEXT: usize = 0x0;
const CSL_PREV: usize = 0x8;
const CE_NAME: usize = 0x0;
const CE_LEVEL: usize = 0x10;
const CE_NUM_CAMERAS: usize = 0x20;
const CE_CAMERAS: usize = 0x28;
const CE_NUM_EFFECTS: usize = 0x48;
const CE_EFFECTS: usize = 0x50;
const CE_NUM_SHOT_EFFECTS: usize = 0x60;
const CE_SHOT_EFFECTS: usize = 0x68;
const CE_SOUNDTRACK: usize = 0xb8;
const CE_NUM_MINITRACKS: usize = 0xc0;
const CE_MINITRACKS: usize = 0xc8;
const CE_NUM_FOGS: usize = 0xe8;
const CE_FOGS: usize = 0xf0;
const CE_NUM_VISSETS: usize = 0x170;
const CE_VISSETS: usize = 0x178;
const CE_NUM_FADES: usize = 0x1f8;
const CE_FADES: usize = 0x200;
const MAX_CUTSCENE_CAMERAS: usize = 4;
const MAX_CUTSCENE_EFFECTS: usize = 2;
const MAX_CUTSCENE_SHOT_EFFECTS: usize = 10;
const MAX_CUTSCENE_MINITRACKS: usize = 4;
const MAX_CUTSCENE_FOGS: usize = 16;
const MAX_CUTSCENE_VISSETS: usize = 16;
const MAX_CUTSCENE_FADES: usize = 16;
const CS_VIS_INDEX: usize = 0x17dc;
const CS_DATA: usize = 0x0;
const CS_PATH_ID: usize = 0x8;
const CS_NUM_SEQ: usize = 0x18;
const CS_CUR_SEQ: usize = 0x1790;
const CS_SEQ_STARTED: usize = 0x1794;
const CS_EFFECT_HANDLES: usize = 0x1798;
const CS_FX_HANDLES: usize = 0x17a0;
const CS_SOUNDTRACK: usize = 0x17c8;
const CS_MINITRACK_SOUNDS: usize = 0x17cc;
const CS_TIME_OFFSET: usize = 0xc;
const CS_END_TIME: usize = 0x10;
const DR_TIMER: usize = 0x0;
const DR_BITMAP: usize = 0x4;
const DR_FLAGS: usize = 0x24; // lifetime bits 0-28, clipped 29, in_use 30, lit 31
const DR_NEXT: usize = 0x28;
const DR_PREV: usize = 0x30;
const DBB_X: usize = 0x8;
const DBB_Y: usize = 0xc;
const DBB_SCROLL: usize = 0x10;
const DBB_W: usize = 0x18;
const DBB_TEXT_HEIGHT: usize = 0x1c;
const DBB_LINES: usize = 0x20;
const DBB_TIMER: usize = 0x2c;
const FX_INSTANCE: usize = 0xb8;
const FX_BITS: usize = 0xd8; // fx_flags bits 0-16, hit_count 17-19, _bits20 20-23, _bits24 24-31
const LOBJ_LAYERS: usize = 0x88;
const PR_FLAGS: usize = 0x0; // used 0, num_planes 1-3, inside 4, shadow 5
const LC_TIMER: usize = 0x18;
const CHI_SIZE: usize = 0xe8;
const CHI_HELD: usize = 0x6c;
const CHI_ACTION: usize = 0x70;
const CHI_STATE: usize = 0x74;
const CHI_CHARACTER: usize = 0x40;
const CHI_TRIGGER_HIT: usize = 0xc0;
const CHI_TRIGGER_HIT_SIZE: usize = 5;
const CHI_PHASE: usize = 0x78;
const CHI_UNKBC: usize = 0xd4;
const CHI_UNKC4: usize = 0xdc;
const CHI_UNKC0: usize = 0xd8;
const CHI_UNKB4: usize = 0xcc;
const CHI_POS: usize = 0x28;
const CHI_TURN_FROM: usize = 0x8c;
const CHI_TURN_TO: usize = 0x90;
const CHI_MOTION_CUR: usize = 0x94;
const CHI_MOTION_PREV: usize = 0xa0;
const CHI_ROOT_OFFSET: usize = 0xac;
const CHI_MOTION_VALID: usize = 0x88;
const CHI_TINT_R: usize = 0xe1;
const CHI_TINT_G: usize = 0xe2;
const CHI_TINT_B: usize = 0xe3;
const CHI_SPEEDS: usize = 0x0;
const CI_NUM_ANIM_SPEEDS: usize = 5;
const CHI_SPEED_SIZE: usize = 8;
const SK_SIZE: usize = 0xd0;
const SK_NEXT: usize = 0x50;
const SK_PREV: usize = 0x54;
const SK_NUM_ROT: usize = 0x48;
const SK_NUM_POS: usize = 0x4c;
const SK_ROT_KEYS: usize = 0x0;
const SK_POS_KEYS: usize = 0x4;
const SK_IS_STATE: usize = 0x5c;
const SK_ROOT_ROTATION: usize = 0x5d;
const SK_NAME: usize = 0x58;
const SK_NUM_MORPHS: usize = 0x94;
const SK_NUM_MORPH_FRAMES: usize = 0x90;
const SK_MORPH_IDS: usize = 0x98;
const SK_MORPHS: usize = 0x9c;
const SK_FILENAME: usize = 0x8;
const SK_BONE_WEIGHTS: usize = 0x88;
const SK_NUM_BONES: usize = 0x84;
const SK_TRACKS: usize = 0x8c;
const SKM_SIZE: usize = 0xc;
const SKM_NUM_KEYS: usize = 0x0;
const SKM_KEYS: usize = 0x4;
const ANIM_TRACK_SIZE: usize = 0x2c;
const ANIM_ROT_KEY_SIZE: usize = 0x14;
const ANIM_POS_KEY_SIZE: usize = 0x28;
const ANIM_VEC_KEY_SIZE: usize = 0x10;
const UC_MASK_DATA: usize = 0x3b8;
const UC_LABEL: usize = 0x2b0;
const UC_MASK_BM: usize = 0x3b4;
const UCB_STATE: usize = 0x3c8;
const UCB_LABEL: usize = 0x2bc;
const USB_STATE: usize = 0x0;
const USB_NEXT: usize = 0x18;
const USB_BM: usize = 0x4;
const UIB_TEXT: usize = 0x2b4;
const UIB_VALID: usize = 0x3b4;
const UIB_INVALID: usize = 0x4b4;
const UIB_FILTER: usize = 0x5f0;
const UIB_BM_CURSOR: usize = 0x5e0;
const UIB_BM_NORMAL: usize = 0x5e4;
const UIB_BM_DISABLED: usize = 0x5e8;
const UBT_TEXT: usize = 0x2b8;
const UBT_NORMAL: usize = 0x3d8;
const UBT_HIGHLIGHTED: usize = 0x3f8;
const UBT_PRESSED: usize = 0x418;
const UBT_DISABLED: usize = 0x438;
const UEL_INITIALIZED: usize = 0x8;
const UEL_TOOLTIPS: usize = 0x128;
const UTT_NEXT: usize = 0x0;
const UTT_PREV: usize = 0x8;
const USL_DEC: usize = 0x2e8;
const USL_INC: usize = 0x2e0;
const USL_DRAG_STATE: usize = 0x2b4;
const UI_SLIDER_IDLE: i32 = 0;
const UST_TEXT: usize = 0x2b0;
const UW_MASK_BM: usize = 0x538;
const UW_BACKGROUND_BM: usize = 0x53c;
const UW_GADGETS: usize = 0x270;
const UG_WINDOW_NEXT: usize = 0x290;
const UG_WINDOW_PREV: usize = 0x288;
const UW_MASK_DATA: usize = 0x540;
const UW_HIDDEN: usize = 0x20;
const UW_NEXT: usize = 0x558;
const IO_ITEM: usize = 0xa8;
const IO_COUNT: usize = 0xb0;
const IO_LEVEL_ITEM: usize = 0xb4;
const IO_IN_CONTAINER: usize = 0xb8;
const CT_MESH_ITEM_TYPE: usize = 0x130;
const CT_NUM_ITEMS: usize = 0x128;
const OB_START_NAVPOINT: usize = 0x40;

extern "C" {
    static mut skeleton_count: c_int;
    static mut skeleton_count_limit: c_int;
    static mut skeleton_mem_used: c_int;

    #[cfg_attr(feature = "retired_object_life", link_name = "rs_file_objects_GameTimer_ctor")] fn object_life_cb_gametimer_ctor(t: *mut u8);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_mem_time_gt_invalidate")] fn object_life_cb_gametimer_invalidate(t: *mut u8);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_combat_reset")] fn object_life_cb_combat_reset(c: *mut u8);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_conversation_clear")] fn object_life_cb_conversation_clear(c: *mut u8);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_conversation_slot_reset")] fn object_life_cb_conversation_slot_reset(s: *mut u8);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_scene_effects_geom_block_clear")] fn object_life_cb_s3d_geom_block_clear(b: *mut u8);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_scene_effects_projector_clear_planes")] fn object_life_cb_clear_planes(p: *mut u8);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_ci_alloc_buffers")] fn object_life_cb_alloc_buffers(ci: *mut u8);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_ci_free_buffers")] fn object_life_cb_free_buffers(ci: *mut u8, unused: c_int);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_matrix_set_from_angles")] fn object_life_cb_set_from_angles(m: *mut u8, p: f32, b: f32, h: f32);
    fn object_life_cb_skeleton_error();
    fn object_life_cb_ca_pool_add_unique(name: *const c_char) -> *mut c_char;
    fn object_life_cb_delete_array(p: *mut u8);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_engine_misc_spline_set_points")] fn object_life_cb_spline_set_points(s: *mut u8, n: c_int, pts: *const u8);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_ui_gadget_bitmap_link")] fn object_life_cb_state_bitmap_link(s: *mut u8, other: *mut u8);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_ui_gadget_bitmap_clear")] fn object_life_cb_state_bitmap_clear(s: *mut u8);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_gr3d_light_desc_reset")] fn object_life_cb_light_desc_reset(l: *mut u8);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_ui_widgets_el_dtor")] fn object_life_cb_ui_element_dtor(e: *mut u8);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_ui_window_dtor")] fn object_life_cb_ui_window_dtor(w: *mut u8);
    #[cfg_attr(feature = "retired_object_life", link_name = "rs_obj_link_new")] fn object_life_cb_obj_link_new(o: *mut u8, ty: c_int);
    fn strcpy(d: *mut c_char, s: *const c_char) -> *mut c_char;
}

macro_rules! empty_body {
    ($name:ident, $c:ident) => {
        #[no_mangle]
        pub unsafe extern "C" fn $name(_p: *mut u8) {
            count($c);
        }
    };
}

// ---- game/ai.cpp, game/combat.cpp ----------------------------------------------------------------------------------
empty_body!(rs_object_life_ai_state_ctor, C_AI_STATE_CTOR);
empty_body!(rs_object_life_ai_state_dtor, C_AI_STATE_DTOR);

/// living_combat::living_combat 0x4681b0: the timer's placement construction, then reset().
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_living_combat_ctor(p: *mut u8) {
    count(C_LIVING_COMBAT_CTOR);
    object_life_cb_gametimer_ctor(p.add(LC_TIMER));
    object_life_cb_combat_reset(p);
}

// ---- levelscripts: conversation.cpp, conversationctl.cpp ---------------------------------------------------------
unsafe fn list_init(h: *mut u8, next: usize, prev: usize) {
    wr::<*mut u8>(h, next, h);
    wr::<*mut u8>(h, prev, h);
}
unsafe fn list_append(h: *mut u8, e: *mut u8, next: usize, prev: usize) {
    let hp: *mut u8 = rd(h, prev);
    wr::<*mut u8>(e, prev, hp);
    wr::<*mut u8>(e, next, h);
    wr::<*mut u8>(hp, next, e);
    wr::<*mut u8>(h, prev, e);
}

/// conversation::conversation 0x4d7b80.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_conversation_ctor(p: *mut u8) {
    count(C_CONVERSATION_CTOR);
    wr::<c_int>(p, CONV_LEVEL, -1);
    object_life_cb_conversation_clear(p);
    list_init(p.add(CONV_TOPIC_LIST), CTE_NEXT, CTE_PREV);
    list_init(p.add(CONV_FREE), CTE_NEXT, CTE_PREV);
    for i in 0..16 {
        list_append(p.add(CONV_FREE), p.add(CONV_ENTRIES + i * CTE_SIZE), CTE_NEXT, CTE_PREV);
    }
}

/// conversation_controller::conversation_controller 0x4d8ce0.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_conversation_controller_ctor(p: *mut u8) {
    count(C_CONVERSATION_CONTROLLER_CTOR);
    wr::<c_int>(p, CC_STATE, 0);
    list_init(p.add(CC_ACTIVE), CSL_NEXT, CSL_PREV);
    list_init(p.add(CC_FREE), CSL_NEXT, CSL_PREV);
    for i in 0..16 {
        list_append(p.add(CC_FREE), p.add(CC_SLOTS + i * CSL_SIZE), CSL_NEXT, CSL_PREV);
    }
}

/// conversation_slot::conversation_slot 0x4d8ca0.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_conversation_slot_ctor(p: *mut u8) {
    count(C_CONVERSATION_SLOT_CTOR);
    wr::<*mut u8>(p, CSL_PREV, null_mut());
    wr::<*mut u8>(p, CSL_NEXT, null_mut());
    object_life_cb_conversation_slot_reset(p);
}
empty_body!(rs_object_life_conversation_slot_dtor, C_CONVERSATION_SLOT_DTOR);

// ---- summoner: the cutscene and its camera ----------------------------------------------------------------------
/// cutscene_entry::cutscene_entry 0x4349b0 (flags and script are left alone).
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_cutscene_entry_ctor(p: *mut u8) {
    count(C_CUTSCENE_ENTRY_CTOR);
    wr::<*mut u8>(p, CE_NAME, null_mut());
    wr::<*mut u8>(p, CE_LEVEL, null_mut());
    let nulls = |num: usize, arr: usize, n: usize| {
        wr::<i16>(p, num, 0);
        for i in 0..n {
            wr::<*mut u8>(p, arr + i * 8, null_mut());
        }
    };
    nulls(CE_NUM_CAMERAS, CE_CAMERAS, MAX_CUTSCENE_CAMERAS);
    nulls(CE_NUM_EFFECTS, CE_EFFECTS, MAX_CUTSCENE_EFFECTS);
    nulls(CE_NUM_SHOT_EFFECTS, CE_SHOT_EFFECTS, MAX_CUTSCENE_SHOT_EFFECTS);
    wr::<*mut u8>(p, CE_SOUNDTRACK, null_mut());
    nulls(CE_NUM_MINITRACKS, CE_MINITRACKS, MAX_CUTSCENE_MINITRACKS);
    nulls(CE_NUM_FOGS, CE_FOGS, MAX_CUTSCENE_FOGS);
    nulls(CE_NUM_VISSETS, CE_VISSETS, MAX_CUTSCENE_VISSETS);
    nulls(CE_NUM_FADES, CE_FADES, MAX_CUTSCENE_FADES);
}

/// cutscene::cutscene 0x4350b0 (cur_fade_event is not set).
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_cutscene_ctor(p: *mut u8) {
    count(C_CUTSCENE_CTOR);
    wr::<c_int>(p, CS_VIS_INDEX, -1);
    wr::<*mut u8>(p, CS_DATA, null_mut());
    wr::<c_int>(p, CS_PATH_ID, -1);
    wr::<i16>(p, CS_NUM_SEQ, -1);
    wr::<i16>(p, CS_CUR_SEQ, -1);
    wr::<u8>(p, CS_SEQ_STARTED, 0);
    for i in 0..MAX_CUTSCENE_EFFECTS {
        wr::<c_int>(p, CS_EFFECT_HANDLES + i * 4, -1);
    }
    for i in 0..MAX_CUTSCENE_SHOT_EFFECTS {
        wr::<c_int>(p, CS_FX_HANDLES + i * 4, -1);
    }
    wr::<c_int>(p, CS_SOUNDTRACK, -1);
    for i in 0..MAX_CUTSCENE_MINITRACKS {
        wr::<c_int>(p, CS_MINITRACK_SOUNDS + i * 4, -1);
    }
    wr::<f32>(p, CS_TIME_OFFSET, -1.0);
    wr::<f32>(p, CS_END_TIME, -1.0);
}
empty_body!(rs_object_life_cutscene_dtor, C_CUTSCENE_DTOR);
empty_body!(rs_object_life_cutscene_camera_sequence_dtor, C_CUTSCENE_CAMERA_SEQUENCE_DTOR);
empty_body!(rs_object_life_camera_sequence_dtor, C_CAMERA_SEQUENCE_DTOR);

// ---- game: decals, projectors, dialogue boxes, effects, level objects, the tentacle beast -----------------------
/// decal_record::decal_record 0x4bbed0.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_decal_record_ctor(p: *mut u8) {
    count(C_DECAL_RECORD_CTOR);
    object_life_cb_gametimer_invalidate(p.add(DR_TIMER));
    wr::<c_int>(p, DR_BITMAP, -1);
    wr::<*mut u8>(p, DR_PREV, null_mut());
    wr::<*mut u8>(p, DR_NEXT, rd::<*mut u8>(p, DR_PREV));
    wr::<u32>(p, DR_FLAGS, rd::<u32>(p, DR_FLAGS) & !(1 << 29));
    wr::<u32>(p, DR_FLAGS, rd::<u32>(p, DR_FLAGS) & !(1 << 30));
}

/// s3d_geom_block::s3d_geom_block 0x4bcd40.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_s3d_geom_block_ctor(p: *mut u8) {
    count(C_S3D_GEOM_BLOCK_CTOR);
    object_life_cb_s3d_geom_block_clear(p);
}

empty_body!(rs_object_life_dialogue_box_ctor, C_DIALOGUE_BOX_CTOR);
empty_body!(rs_object_life_dialogue_topic_list_ctor, C_DIALOGUE_TOPIC_LIST_CTOR);

/// dialogue_box_base::dialogue_box_base 0x4d70f0.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_dialogue_box_base_ctor(p: *mut u8) {
    count(C_DIALOGUE_BOX_BASE_CTOR);
    wr::<c_int>(p, DBB_X, 0);
    wr::<c_int>(p, DBB_Y, 0);
    wr::<c_int>(p, DBB_SCROLL, 0);
    wr::<c_int>(p, DBB_W, 0);
    wr::<c_int>(p, DBB_TEXT_HEIGHT, 0);
    wr::<c_int>(p, DBB_LINES, 0);
    object_life_cb_gametimer_invalidate(p.add(DBB_TIMER));
}
empty_body!(rs_object_life_dialogue_box_base_dtor, C_DIALOGUE_BOX_BASE_DTOR);

/// effect_object::effect_object 0x489d30: type, bits 20-23 cleared, 24-31 set, no instance.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_effect_object_ctor(p: *mut u8) {
    count(C_EFFECT_OBJECT_CTOR);
    wr::<c_int>(p, OB_TYPE, 0);
    wr::<u32>(p, FX_BITS, rd::<u32>(p, FX_BITS) & !0x00f0_0000);
    wr::<u32>(p, FX_BITS, rd::<u32>(p, FX_BITS) | 0xff00_0000);
    wr::<*mut u8>(p, FX_INSTANCE, null_mut());
}
empty_body!(rs_object_life_effect_object_dtor, C_EFFECT_OBJECT_DTOR);

/// lobj::lobj 0x4775e0: the four layer bytes as one -1 word.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_lobj_ctor(p: *mut u8) {
    count(C_LOBJ_CTOR);
    wr::<c_int>(p, LOBJ_LAYERS, -1);
}

/// projector_record::projector_record 0x4c0670.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_projector_record_ctor(p: *mut u8) {
    count(C_PROJECTOR_RECORD_CTOR);
    object_life_cb_clear_planes(p);
    wr::<u32>(p, PR_FLAGS, rd::<u32>(p, PR_FLAGS) & !0x20);
}

/// shadow_record::shadow_record 0x4c0690 (after the base's).
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_shadow_record_ctor(p: *mut u8) {
    count(C_SHADOW_RECORD_CTOR);
    wr::<u32>(p, PR_FLAGS, rd::<u32>(p, PR_FLAGS) | 0x20);
}
empty_body!(rs_object_life_tentacle_slot_ctor, C_TENTACLE_SLOT_CTOR);

// ---- vsdk: the character records, instances, matrices, skeletons --------------------------------------------------
empty_body!(rs_object_life_ca_character_ctor, C_CA_CHARACTER_CTOR);
empty_body!(rs_object_life_ca_character_dtor, C_CA_CHARACTER_DTOR);

/// character_instance::character_instance(ca_character *) 0x519700.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_character_instance_ctor_ca(p: *mut u8, ch: *mut u8) {
    count(C_CHARACTER_INSTANCE_CTOR_CA);
    write_bytes(p, 0, CHI_SIZE);
    wr::<c_int>(p, CHI_HELD, -1);
    wr::<c_int>(p, CHI_ACTION, -1);
    wr::<c_int>(p, CHI_STATE, -1);
    wr::<*mut u8>(p, CHI_CHARACTER, ch);
    object_life_cb_alloc_buffers(p);
    write_bytes(p.add(CHI_TRIGGER_HIT), 0, CHI_TRIGGER_HIT_SIZE);
    wr::<f32>(p, CHI_PHASE, 0.0);
    wr::<f32>(p, CHI_UNKBC, 2.0);
    wr::<f32>(p, CHI_UNKC4, 0.8);
    wr::<c_int>(p, CHI_UNKC0, -1);
    wr::<c_int>(p, CHI_UNKB4, 0xff);
    wr::<V3>(p, CHI_POS, V3::default());
    wr::<f32>(p, CHI_TURN_FROM, 0.0);
    wr::<f32>(p, CHI_TURN_TO, 0.0);
    wr::<V3>(p, CHI_MOTION_CUR, V3::default());
    wr::<V3>(p, CHI_MOTION_PREV, rd::<V3>(p, CHI_MOTION_CUR));
    wr::<V3>(p, CHI_ROOT_OFFSET, V3::default());
    wr::<u8>(p, CHI_MOTION_VALID, 0);
    wr::<u8>(p, CHI_TINT_R, 0xff);
    wr::<u8>(p, CHI_TINT_G, 0xff);
    wr::<u8>(p, CHI_TINT_B, 0xff);
    for i in 0..CI_NUM_ANIM_SPEEDS {
        wr::<c_int>(p, CHI_SPEEDS + i * CHI_SPEED_SIZE, -1);
        wr::<f32>(p, CHI_SPEEDS + i * CHI_SPEED_SIZE + 4, 1.0);
    }
}

/// character_instance::character_instance() 0x5196b0: all zero.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_character_instance_ctor(p: *mut u8) {
    count(C_CHARACTER_INSTANCE_CTOR);
    write_bytes(p, 0, CHI_SIZE);
}

/// character_instance::~character_instance 0x519840.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_character_instance_dtor(p: *mut u8) {
    count(C_CHARACTER_INSTANCE_DTOR);
    if !rd::<*mut u8>(p, CHI_CHARACTER).is_null() {
        object_life_cb_free_buffers(p, 1);
    }
}

/// matrix43::matrix43(r, u, f, p) 0x5113f0.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_matrix43_ctor_rufp(m: *mut f32, r: *const V3, u: *const V3, f: *const V3,
                                                           p: *const V3) {
    count(C_MATRIX43_CTOR_RUFP);
    for (row, v) in [r, u, f, p].iter().enumerate() {
        *m.add(row * 3) = (**v).x;
        *m.add(row * 3 + 1) = (**v).y;
        *m.add(row * 3 + 2) = (**v).z;
    }
}

/// matrix43::matrix43(pos, rot) 0x511450.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_matrix43_ctor_pos_rot(m: *mut f32, pos: *const V3, rot: *const M3) {
    count(C_MATRIX43_CTOR_POS_ROT);
    for (row, v) in [&(*rot).r, &(*rot).u, &(*rot).f, &*pos].iter().enumerate() {
        *m.add(row * 3) = v.x;
        *m.add(row * 3 + 1) = v.y;
        *m.add(row * 3 + 2) = v.z;
    }
}

/// matrix::matrix(r, u, f) 0x50fad0.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_matrix_ctor_ruf(m: *mut M3, r: *const V3, u: *const V3, f: *const V3) {
    count(C_MATRIX_CTOR_RUF);
    (*m).r = *r;
    (*m).u = *u;
    (*m).f = *f;
}

/// matrix::matrix(const matrix &) 0x50faa0: the 36 bytes.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_matrix_ctor_copy(m: *mut u8, src: *const u8) {
    count(C_MATRIX_CTOR_COPY);
    core::ptr::copy(src, m, 0x24);
}

/// matrix::matrix(float p, float b, float h) 0x50fb80.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_matrix_ctor_angles(m: *mut u8, p: f32, b: f32, h: f32) {
    count(C_MATRIX_CTOR_ANGLES);
    object_life_cb_set_from_angles(m, p, b, h);
}

/// skeleton::skeleton(filename, name, is_state, unused, root_rotation) 0x543d50.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_skeleton_ctor(p: *mut u8, filename: *const c_char, name: *const c_char,
                                                      is_state: bool, _unused: c_int, root_rotation: bool) {
    count(C_SKELETON_CTOR);
    skeleton_count = skeleton_count.wrapping_add(1);
    if skeleton_count_limit >= 0 && skeleton_count > skeleton_count_limit {
        // VSDK_ERROR: for (;;) DebugError(...)
        loop {
            object_life_cb_skeleton_error();
        }
    }
    wr::<c_int>(p, SK_NUM_ROT, 0);
    wr::<c_int>(p, SK_NUM_POS, 0);
    wr::<u32>(p, SK_ROT_KEYS, 0);
    wr::<u32>(p, SK_POS_KEYS, 0);
    wr::<bool>(p, SK_IS_STATE, is_state);
    wr::<bool>(p, SK_ROOT_ROTATION, root_rotation);
    let pooled = object_life_cb_ca_pool_add_unique(name);
    wr::<u32>(p, SK_NAME, pooled as usize as u32); // a __ptr32 field
    wr::<c_int>(p, SK_NUM_MORPHS, 0);
    wr::<c_int>(p, SK_NUM_MORPH_FRAMES, 0);
    wr::<u32>(p, SK_MORPH_IDS, 0);
    wr::<u32>(p, SK_MORPHS, 0);
    strcpy(p.add(SK_FILENAME) as *mut c_char, filename);
}

/// The __ptr32 fields of a skeleton: zero-extended.
#[inline(always)]
unsafe fn p32(p: *mut u8, off: usize) -> *mut u8 {
    rd::<u32>(p, off) as usize as *mut u8
}

/// skeleton::~skeleton 0x543e10.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_skeleton_dtor(p: *mut u8) {
    count(C_SKELETON_DTOR);
    skeleton_count = skeleton_count.wrapping_sub(1);
    skeleton_mem_used = skeleton_mem_used.wrapping_sub(SK_SIZE as c_int);
    // list_remove(this) through the __ptr32 links
    let next = p32(p, SK_NEXT);
    let prev = p32(p, SK_PREV);
    wr::<u32>(prev, SK_NEXT, next as usize as u32);
    wr::<u32>(next, SK_PREV, prev as usize as u32);
    wr::<u32>(p, SK_NEXT, 0);
    wr::<u32>(p, SK_PREV, 0);
    let num_bones: c_int = rd(p, SK_NUM_BONES);
    if !p32(p, SK_BONE_WEIGHTS).is_null() {
        object_life_cb_delete_array(p32(p, SK_BONE_WEIGHTS));
        skeleton_mem_used = skeleton_mem_used.wrapping_sub(num_bones);
    }
    if !p32(p, SK_TRACKS).is_null() {
        object_life_cb_delete_array(p32(p, SK_TRACKS));
        skeleton_mem_used = skeleton_mem_used.wrapping_sub(rd::<c_int>(p, SK_NUM_BONES).wrapping_mul(ANIM_TRACK_SIZE as c_int));
    }
    if !p32(p, SK_ROT_KEYS).is_null() {
        object_life_cb_delete_array(p32(p, SK_ROT_KEYS));
        skeleton_mem_used = skeleton_mem_used.wrapping_sub(rd::<c_int>(p, SK_NUM_ROT).wrapping_mul(ANIM_ROT_KEY_SIZE as c_int));
    }
    if !p32(p, SK_POS_KEYS).is_null() {
        object_life_cb_delete_array(p32(p, SK_POS_KEYS));
        skeleton_mem_used = skeleton_mem_used.wrapping_sub(rd::<c_int>(p, SK_NUM_POS).wrapping_mul(ANIM_POS_KEY_SIZE as c_int));
    }
    if !p32(p, SK_MORPH_IDS).is_null() {
        object_life_cb_delete_array(p32(p, SK_MORPH_IDS));
        wr::<u32>(p, SK_MORPH_IDS, 0);
        skeleton_mem_used = skeleton_mem_used.wrapping_sub(rd::<c_int>(p, SK_NUM_MORPHS).wrapping_mul(4));
    }
    if !p32(p, SK_MORPHS).is_null() {
        let mut i: c_int = 0;
        while i < rd::<c_int>(p, SK_NUM_MORPHS) {
            let m = p32(p, SK_MORPHS).add(i as usize * SKM_SIZE);
            object_life_cb_delete_array(p32(m, SKM_KEYS));
            let nk = rd::<i16>(p32(p, SK_MORPHS).add(i as usize * SKM_SIZE), SKM_NUM_KEYS) as c_int;
            skeleton_mem_used = skeleton_mem_used.wrapping_sub(nk.wrapping_mul(ANIM_VEC_KEY_SIZE as c_int));
            i += 1;
        }
        object_life_cb_delete_array(p32(p, SK_MORPHS));
        wr::<u32>(p, SK_MORPHS, 0);
        skeleton_mem_used = skeleton_mem_used.wrapping_sub(rd::<c_int>(p, SK_NUM_MORPHS).wrapping_mul(SKM_SIZE as c_int));
    }
    wr::<u8>(p, SK_FILENAME, 0);
}
empty_body!(rs_object_life_vim_ctor, C_VIM_CTOR);

/// spline::spline(int, const vector3 *) 0x558e20.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_spline_ctor(p: *mut u8, n: c_int, pts: *const u8) {
    count(C_SPLINE_CTOR);
    object_life_cb_spline_set_points(p, n, pts);
}

// ---- vsdk: the interface classes ------------------------------------------------------------------------------------
/// ui_container::ui_container 0x553560.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_ui_container_ctor(p: *mut u8) {
    count(C_UI_CONTAINER_CTOR);
    wr::<*mut u8>(p, UC_MASK_DATA, null_mut());
    wr::<u8>(p, UC_LABEL, 0);
    wr::<c_int>(p, UC_MASK_BM, -1);
}

/// ui_checkbox::ui_checkbox 0x553ce0.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_ui_checkbox_ctor(p: *mut u8) {
    count(C_UI_CHECKBOX_CTOR);
    wr::<c_int>(p, UCB_STATE, 0);
    wr::<u8>(p, UCB_LABEL, 0);
}
empty_body!(rs_object_life_ui_gadget_ctor, C_UI_GADGET_CTOR);
empty_body!(rs_object_life_ui_gadget_dtor, C_UI_GADGET_DTOR);

/// ui_state_bitmap::ui_state_bitmap 0x52c930.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_ui_state_bitmap_ctor(p: *mut u8) {
    count(C_UI_STATE_BITMAP_CTOR);
    wr::<c_int>(p, USB_STATE, 0);
    wr::<*mut u8>(p, USB_NEXT, p);
    wr::<c_int>(p, USB_BM, -1);
}

/// ui_state_bitmap::~ui_state_bitmap 0x52c950.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_ui_state_bitmap_dtor(p: *mut u8) {
    count(C_UI_STATE_BITMAP_DTOR);
    object_life_cb_state_bitmap_clear(p);
}

/// gr_light_desc::gr_light_desc 0x50f3e0 (the vector3 constructor call is MSVC's only).
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_gr_light_desc_ctor(p: *mut u8) {
    count(C_GR_LIGHT_DESC_CTOR);
    object_life_cb_light_desc_reset(p);
}

/// ui_inputbox::ui_inputbox 0x5526b0.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_ui_inputbox_ctor(p: *mut u8) {
    count(C_UI_INPUTBOX_CTOR);
    wr::<u8>(p, UIB_TEXT, 0);
    wr::<u8>(p, UIB_VALID, 0);
    wr::<u8>(p, UIB_INVALID, 0);
    wr::<*mut u8>(p, UIB_FILTER, null_mut());
    wr::<c_int>(p, UIB_BM_CURSOR, -1);
    wr::<c_int>(p, UIB_BM_NORMAL, -1);
    wr::<c_int>(p, UIB_BM_DISABLED, -1);
}

/// ui_button::ui_button 0x526f70: the four state bitmaps in one ring.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_ui_button_ctor(p: *mut u8) {
    count(C_UI_BUTTON_CTOR);
    wr::<u8>(p, UBT_TEXT, 0);
    object_life_cb_state_bitmap_link(p.add(UBT_HIGHLIGHTED), p.add(UBT_NORMAL));
    object_life_cb_state_bitmap_link(p.add(UBT_PRESSED), p.add(UBT_HIGHLIGHTED));
    object_life_cb_state_bitmap_link(p.add(UBT_DISABLED), p.add(UBT_PRESSED));
}

/// ui_element::~ui_element 0x542d40: ui_element::dtor (not virtual here).
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_ui_element_dtor(p: *mut u8) {
    count(C_UI_ELEMENT_DTOR);
    object_life_cb_ui_element_dtor(p);
}

/// ui_element::ui_element 0x542d20.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_ui_element_ctor(p: *mut u8) {
    count(C_UI_ELEMENT_CTOR);
    wr::<u8>(p, UEL_INITIALIZED, 0);
    wr::<*mut u8>(p, UEL_TOOLTIPS + UTT_PREV, p.add(UEL_TOOLTIPS));
    wr::<*mut u8>(p, UEL_TOOLTIPS + UTT_NEXT, p.add(UEL_TOOLTIPS));
}

/// ui_slider_base::ui_slider_base 0x55e780.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_ui_slider_base_ctor(p: *mut u8) {
    count(C_UI_SLIDER_BASE_CTOR);
    wr::<*mut u8>(p, USL_DEC, null_mut());
    wr::<*mut u8>(p, USL_INC, null_mut());
    wr::<c_int>(p, USL_DRAG_STATE, UI_SLIDER_IDLE);
}
empty_body!(rs_object_life_ui_tooltip_dtor, C_UI_TOOLTIP_DTOR);

/// ui_static::ui_static 0x527ea0.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_ui_static_ctor(p: *mut u8) {
    count(C_UI_STATIC_CTOR);
    wr::<u8>(p, UST_TEXT, 0);
}

/// ui_window::ui_window 0x52b020.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_ui_window_ctor(p: *mut u8) {
    count(C_UI_WINDOW_CTOR);
    wr::<c_int>(p, UW_MASK_BM, -1);
    wr::<c_int>(p, UW_BACKGROUND_BM, -1);
    wr::<*mut u8>(p, UW_GADGETS + UG_WINDOW_NEXT, p.add(UW_GADGETS));
    wr::<*mut u8>(p, UW_GADGETS + UG_WINDOW_PREV, p.add(UW_GADGETS));
    wr::<*mut u8>(p, UW_MASK_DATA, null_mut());
    wr::<u8>(p, UW_HIDDEN, 0);
    wr::<*mut u8>(p, UW_NEXT, null_mut());
}

/// ui_window::~ui_window 0x52b0a0: ui_window::dtor (static in a destructor).
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_ui_window_dtor(p: *mut u8) {
    count(C_UI_WINDOW_DTOR);
    object_life_cb_ui_window_dtor(p);
}

// ---- game/objects.cpp ---------------------------------------------------------------------------------------------
/// item_obj::item_obj 0x46a150.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_item_obj_ctor(p: *mut u8) {
    count(C_ITEM_OBJ_CTOR);
    wr::<*mut u8>(p, IO_ITEM, null_mut());
    wr::<c_int>(p, IO_COUNT, 0);
    wr::<c_int>(p, OB_TYPE, 0);
    wr::<c_int>(p, IO_LEVEL_ITEM, -1);
    wr::<*mut u8>(p, IO_IN_CONTAINER, null_mut());
}
empty_body!(rs_object_life_item_obj_dtor, C_ITEM_OBJ_DTOR);

/// container::container 0x46a890.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_container_ctor(p: *mut u8) {
    count(C_CONTAINER_CTOR);
    wr::<c_int>(p, CT_MESH_ITEM_TYPE, -1);
    wr::<c_int>(p, CT_NUM_ITEMS, 0);
    wr::<c_int>(p, OB_TYPE, 0);
}

/// container::~container 0x46a8e0.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_container_dtor(p: *mut u8) {
    count(C_CONTAINER_DTOR);
    wr::<c_int>(p, OB_TYPE, 0);
    wr::<c_int>(p, CT_NUM_ITEMS, 0);
}

/// obj::obj() 0x469a70.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_obj_ctor(p: *mut u8) {
    count(C_OBJ_CTOR);
    wr::<c_int>(p, OB_TYPE, 0);
    wr::<c_int>(p, OB_HANDLE, 0);
    wr::<u32>(p, OB_FLAGS, 0);
    wr::<*mut u8>(p, OB_START_NAVPOINT, null_mut());
    wr::<V3>(p, OB_CENTRE, V3::default());
}

/// obj::obj(int) 0x469b10.
#[no_mangle]
pub unsafe extern "C" fn rs_object_life_obj_ctor_int(p: *mut u8, ty: c_int) {
    count(C_OBJ_CTOR_INT);
    if ty == 0 {
        return;
    }
    object_life_cb_obj_link_new(p, ty);
}
