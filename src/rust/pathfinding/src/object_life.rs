//! Round 12 of the parallel Rust port (2026-12-20): the module object_life (src/rust/notes/object_life.md): the spell
//! cast (`spell_cast_execute`, `spell_spawn_creature`), the objects' constructors, destructors and deinit, the
//! quaternion and matrix constructors, the screenshot and the small rest, from several units (the ledger is in the
//! notes).
//!
//! Each `rs_object_life_<name>` export behaves as the C++ function of the 64-bit player build (clang x64,
//! `-ffp-eval-method=double -O2`, FIXED_BUILD and EXPERIMENTAL_BUILD):
//! - a float expression of more than one operation is evaluated in double and rounded at the store, the argument,
//!   the cast or the return; a single float operation is written in f32 (one rounding either way);
//! - the vector3 operators round each component; `cross` computes each component in double.
//!
//! All data stays C++'s, reached by plain names (globals) or byte offsets (records; the same numbers are
//! static_asserts in src/decomp/include/engine/rust/object_life_rust.h). Every call out of the module goes through
//! the `extern "C"` shims `object_life_cb_*` of src/decomp/modern/rust_object_life.cpp. Calls between the module's
//! ported functions are plain Rust calls, counted.
//!
//! `cargo test` builds only the arithmetic (`maths`) and its tests.

#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case, clippy::missing_safety_doc, dead_code)]

/// The counters' order (the glue's fn_names follow it).
pub const C_SPELL_CAST_EXECUTE: usize = 0;
pub const C_SPELL_SPAWN_CREATURE: usize = 1;
pub const C_QUAT_FROM_MATRIX_REF: usize = 2;
pub const C_QUAT_FROM_MATRIX_PTR: usize = 3;
pub const C_PROCESS_ANIM: usize = 4;
pub const C_FILL_LOCOMOTION_ANIMS: usize = 5;
pub const C_ANIM_LOD_SKIP: usize = 6;
pub const C_OBJ_DEINIT: usize = 7;
pub const C_ITEM_OBJ_DEINIT: usize = 8;
pub const C_CONTAINER_DEINIT: usize = 9;
pub const C_EFFECT_OBJECT_DEINIT: usize = 10;
pub const C_SUMMON_STASH: usize = 11;
pub const C_SUMMON_RESTORE: usize = 12;
pub const C_CREATE_CHARACTER_INSTANCE: usize = 13;
pub const C_CAMSEQ_GET_POS: usize = 14;
pub const C_CAMSEQ_GET_ORIENT: usize = 15;
pub const C_OP_MUL_FV: usize = 16;
pub const C_COLOR_CTOR: usize = 17;
pub const C_EMPTY_FUNCTION: usize = 18;
pub const C_FX_SUMMON_HOOK: usize = 19;
pub const C_COUNT: usize = 20;

/// The quaternion conversions and the small float functions, as plain functions on values (host-testable).
pub mod maths;

#[cfg(not(test))]
rs_counters!(rs_object_life_counters, ObjectLifeCounters, C_COUNT);

#[cfg(not(test))]
mod spell;
#[cfg(not(test))]
pub use spell::*;
#[cfg(not(test))]
mod objs;
#[cfg(not(test))]
pub use objs::*;
#[cfg(not(test))]
mod small;
#[cfg(not(test))]
pub use small::*;

/// The C++ layouts (64-bit) shared by the submodules.
#[cfg(not(test))]
pub(crate) mod lay {
    #[repr(C)]
    #[derive(Clone, Copy, Default, PartialEq, Debug)]
    pub struct V3 {
        pub x: f32,
        pub y: f32,
        pub z: f32,
    }
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    pub struct M3 {
        pub r: V3,
        pub u: V3,
        pub f: V3,
    }
    const _: () = assert!(core::mem::size_of::<M3>() == 0x24);

    #[inline(always)]
    pub unsafe fn rd<T: Copy>(p: *const u8, off: usize) -> T {
        core::ptr::read_unaligned(p.add(off) as *const T)
    }
    #[inline(always)]
    pub unsafe fn wr<T>(p: *mut u8, off: usize, v: T) {
        core::ptr::write_unaligned(p.add(off) as *mut T, v)
    }
    #[inline(always)]
    pub unsafe fn at<T>(p: *mut u8, off: usize) -> *mut T {
        p.add(off) as *mut T
    }
    #[inline(always)]
    pub fn add(a: V3, b: V3) -> V3 {
        V3 { x: a.x + b.x, y: a.y + b.y, z: a.z + b.z }
    }
    #[inline(always)]
    pub fn sub(a: V3, b: V3) -> V3 {
        V3 { x: a.x - b.x, y: a.y - b.y, z: a.z - b.z }
    }
    /// vector3::cross: each component in double, rounded at the constructor.
    #[inline(always)]
    pub fn cross(a: V3, v: V3) -> V3 {
        let w = |x: f32| x as f64;
        V3 {
            x: (w(a.y) * w(v.z) - w(a.z) * w(v.y)) as f32,
            y: (w(a.z) * w(v.x) - w(a.x) * w(v.z)) as f32,
            z: (w(a.x) * w(v.y) - w(a.y) * w(v.x)) as f32,
        }
    }
    /// vector3::len_sq (inline): the sum in double, rounded at the return.
    #[inline(always)]
    pub fn len_sq(a: V3) -> f32 {
        let w = |x: f32| x as f64;
        (w(a.x) * w(a.x) + w(a.y) * w(a.y) + w(a.z) * w(a.z)) as f32
    }

    // obj (0x98) and Character (0x828): obj's fields first.
    pub const OB_NEXT: usize = 0x8;
    pub const OB_PREV: usize = 0x10;
    pub const OB_TYPE: usize = 0x18;
    pub const OB_POS: usize = 0x1c;
    pub const OB_CENTRE: usize = 0x34;
    pub const OB_ORIENT: usize = 0x48;
    pub const OB_HANDLE: usize = 0x90;
    pub const OB_FLAGS: usize = 0x94;
    pub const CH_SIZE: usize = 0x828;
    pub const CH_INSTANCE: usize = 0x328;
    pub const CH_LIVE_NEXT: usize = 0x330;
    pub const CH_LIVE_PREV: usize = 0x338;
    pub const CH_FLAGS: usize = 0x340;
    pub const CH_AI: usize = 0x348;
    pub const CH_AI_CAST_POINT: usize = CH_AI + 0x70;
    pub const CH_AI_GROUP: usize = CH_AI + 0x1c8;
    pub const CH_LOCO_ANIMS: usize = 0x610;
    pub const CH_LAYER: usize = 0x6f0;
    pub const CH_LOCO_BLEND: usize = 0x70c;
    pub const CH_CUR_ANIM: usize = 0x730;
    pub const CH_CUR_MOVE: usize = 0x738;
    pub const CH_INFO: usize = 0x788;
    pub const CH_EQUIPMENT: usize = 0x7c8;
    pub const CH_ANIM_LOD_COUNTER: usize = 0x818;
    // char_info, Player, ai_group, skill_info, spell_info, effect_object, character_instance, Mempool.
    pub const CI_SIZE: usize = 0x488;
    pub const CI_SPECIES: usize = 0x20;
    pub const PL_NEXT: usize = 0x0;
    pub const PL_HANDLE: usize = 0x14;
    pub const AG_NUM_ENEMIES: usize = 0x1c;
    pub const AG_ENEMIES: usize = 0x20;
    pub const SK_SIZE: usize = 0x48;
    pub const SK_SPELL: usize = 0x1c;
    pub const SP_SIZE: usize = 0xa8;
    pub const SP_DISTANCE: usize = 0x98;
    pub const FX_HANDLE: usize = 0x90;
    pub const FX_NEXT: usize = 0xa8;
    pub const FX_KIND: usize = 0xc0;
    pub const FX_SOURCE: usize = 0xc8;
    pub const FX_OWNER: usize = 0xd0;
    pub const CHI_CHARACTER: usize = 0x40;
    pub const CHI_ACTION_ANIM: usize = 0x70;
    pub const MP_OFFSET: usize = 0xc;
    // spell_cast_request (0x68) and spell_cast_params (0x34).
    pub const RQ_SIZE: usize = 0x68;
    pub const RQ_CASTER: usize = 0x0;
    pub const RQ_SPELL: usize = 0x8;
    pub const RQ_TARGET: usize = 0xc;
    pub const RQ_TARGET_POS: usize = 0x10;
    pub const RQ_LAYER: usize = 0x18;
    pub const RQ_UNK14: usize = 0x1c;
    pub const RQ_SOURCE_TYPE: usize = 0x20;
    pub const RQ_UNK1C: usize = 0x24;
    pub const RQ_PARAMS: usize = 0x30;
    pub const PARAMS_SIZE: usize = 0x34;

    pub const MAX_SKILLS: i32 = 84;
    pub const GF_MULTIPLAYER: i32 = 2;

    /// A 16-byte aligned stack record (the local Character list heads, the request).
    #[repr(C, align(16))]
    pub struct Rec<const N: usize>(pub [u8; N]);
    impl<const N: usize> Rec<N> {
        #[inline(always)]
        pub fn zeroed() -> Self {
            Rec([0; N])
        }
        #[inline(always)]
        pub fn p(&mut self) -> *mut u8 {
            self.0.as_mut_ptr()
        }
    }
}
